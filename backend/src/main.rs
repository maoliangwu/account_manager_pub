use std::{fs, net::SocketAddr, str::FromStr};

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post, put},
    Json, Router,
};
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
    Row, SqlitePool,
};
use tower_http::cors::CorsLayer;
use uuid::Uuid;

type AppState = SqlitePool;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Account {
    id: String,
    name: String,
    alias: String,
    last4: String,
    balance: f64,
    account_type: String,
    is_deleted: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AccountUpsertRequest {
    name: String,
    alias: String,
    last4: String,
    balance: f64,
    account_type: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SummaryResponse {
    total_wealth: f64,
    monthly_flow: f64,
    account_count: usize,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TransferRequest {
    from_account_id: String,
    to_account_id: String,
    amount: f64,
    note: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ResetAllBalancesRequest {
    target_balance: Option<f64>,
    account_balances: Option<Vec<ResetBalanceItem>>,
    note: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ResetBalanceItem {
    account_id: String,
    target_balance: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct MessageResponse {
    success: bool,
    message: String,
}

#[derive(Debug, Deserialize)]
struct TxQuery {
    period: Option<String>,
    r#type: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ReportQuery {
    period: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SnapshotQuery {
    page: Option<i64>,
    page_size: Option<i64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct TxRow {
    id: String,
    created_at: String,
    counterparty: String,
    r#type: String,
    amount: f64,
    note: String,
    balance_after: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct TrendPoint {
    date: String,
    volume: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AccountReportRow {
    account_id: String,
    account_name: String,
    account_type: String,
    balance: f64,
    balance_share: f64,
    period_inflow: f64,
    period_outflow: f64,
    net_change: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ReportOverviewResponse {
    period_days: i64,
    total_transfer_volume: f64,
    total_wealth: f64,
    account_count: usize,
    trend: Vec<TrendPoint>,
    account_stats: Vec<AccountReportRow>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SnapshotAccount {
    id: String,
    name: String,
    alias: String,
    last4: String,
    balance: f64,
    account_type: String,
    deleted_at: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SnapshotRow {
    id: String,
    action_type: String,
    action_note: String,
    created_at: String,
    total_wealth: f64,
    account_count: i64,
    accounts: Vec<SnapshotAccount>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SnapshotListResponse {
    items: Vec<SnapshotRow>,
    total: i64,
    page: i64,
    page_size: i64,
}

#[tokio::main]
async fn main() {
    let _ = fs::create_dir_all("data");
    let db_url = "sqlite://data/wealth.db";
    let connect_options = SqliteConnectOptions::from_str(db_url)
        .expect("invalid sqlite url")
        .create_if_missing(true)
        .foreign_keys(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(connect_options)
        .await
        .expect("failed to connect sqlite");

    init_db(&pool).await.expect("failed to init db");
    seed_accounts_if_empty(&pool)
        .await
        .expect("failed to seed accounts");

    let app = Router::new()
        .route("/api/accounts", get(get_accounts).post(create_account))
        .route("/api/accounts/reset-all", post(reset_all_balances))
        .route(
            "/api/accounts/{id}",
            put(update_account).delete(delete_account),
        )
        .route("/api/summary", get(get_summary))
        .route("/api/reports/overview", get(get_report_overview))
        .route("/api/snapshots", get(get_snapshots))
        .route("/api/transfers", post(create_transfer))
        .route("/api/accounts/{id}/transactions", get(get_transactions))
        .with_state(pool)
        .layer(CorsLayer::permissive());

    let addr: SocketAddr = "0.0.0.0:3000".parse().expect("invalid addr");
    println!("Rust backend running at http://{}", addr);
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind");
    axum::serve(listener, app).await.expect("server error");
}

async fn init_db(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS accounts (
          id TEXT PRIMARY KEY,
          name TEXT NOT NULL,
          alias TEXT NOT NULL,
          last4 TEXT NOT NULL,
          balance REAL NOT NULL,
          account_type TEXT NOT NULL DEFAULT 'asset',
          deleted_at TEXT
        );
        "#,
    )
    .execute(pool)
    .await?;

    ensure_column(pool, "accounts", "deleted_at", "ALTER TABLE accounts ADD COLUMN deleted_at TEXT")
        .await?;
    ensure_column(
        pool,
        "accounts",
        "account_type",
        "ALTER TABLE accounts ADD COLUMN account_type TEXT NOT NULL DEFAULT 'asset'",
    )
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS transfers (
          id TEXT PRIMARY KEY,
          from_account_id TEXT NOT NULL,
          to_account_id TEXT NOT NULL,
          event_type TEXT NOT NULL DEFAULT 'transfer',
          amount REAL NOT NULL,
          note TEXT,
          balance_after_from REAL NOT NULL,
          balance_after_to REAL NOT NULL,
          created_at TEXT NOT NULL,
          FOREIGN KEY(from_account_id) REFERENCES accounts(id),
          FOREIGN KEY(to_account_id) REFERENCES accounts(id)
        );
        "#,
    )
    .execute(pool)
    .await?;
    ensure_column(
        pool,
        "transfers",
        "event_type",
        "ALTER TABLE transfers ADD COLUMN event_type TEXT NOT NULL DEFAULT 'transfer'",
    )
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS action_snapshots (
          id TEXT PRIMARY KEY,
          action_type TEXT NOT NULL,
          action_note TEXT NOT NULL,
          created_at TEXT NOT NULL,
          total_wealth REAL NOT NULL,
          account_count INTEGER NOT NULL,
          accounts_json TEXT NOT NULL
        );
        "#,
    )
    .execute(pool)
    .await?;

    // Query hot paths index set: listing active accounts and time-range transfer scans.
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_accounts_deleted_at ON accounts(deleted_at)")
        .execute(pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_transfers_created_at ON transfers(created_at)")
        .execute(pool)
        .await?;
    sqlx::query(
        "CREATE INDEX IF NOT EXISTS idx_transfers_from_created ON transfers(from_account_id, created_at)",
    )
    .execute(pool)
    .await?;
    sqlx::query(
        "CREATE INDEX IF NOT EXISTS idx_transfers_to_created ON transfers(to_account_id, created_at)",
    )
    .execute(pool)
    .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_snapshots_created_at ON action_snapshots(created_at)")
        .execute(pool)
        .await?;

    Ok(())
}

async fn ensure_column(
    pool: &SqlitePool,
    table_name: &str,
    column_name: &str,
    alter_sql: &str,
) -> Result<(), sqlx::Error> {
    let pragma_sql = format!("PRAGMA table_info({})", table_name);
    let rows = sqlx::query(&pragma_sql).fetch_all(pool).await?;
    let exists = rows
        .iter()
        .any(|row| row.get::<String, _>("name") == column_name);
    if !exists {
        sqlx::query(alter_sql).execute(pool).await?;
    }
    Ok(())
}

async fn save_action_snapshot(
    pool: &SqlitePool,
    action_type: &str,
    action_note: &str,
) -> Result<(), sqlx::Error> {
    let rows = sqlx::query(
        "SELECT id, name, alias, last4, balance, account_type, deleted_at FROM accounts ORDER BY id",
    )
    .fetch_all(pool)
    .await?;

    let mut accounts = Vec::new();
    let mut total_wealth = 0.0_f64;
    for row in rows {
        let account_type = row.get::<String, _>("account_type");
        let balance = row.get::<f64, _>("balance");
        if row.get::<Option<String>, _>("deleted_at").is_none() {
            total_wealth += if account_type == "liability" {
                -balance
            } else {
                balance
            };
        }
        accounts.push(SnapshotAccount {
            id: row.get::<String, _>("id"),
            name: row.get::<String, _>("name"),
            alias: row.get::<String, _>("alias"),
            last4: row.get::<String, _>("last4"),
            balance,
            account_type,
            deleted_at: row.get::<Option<String>, _>("deleted_at"),
        });
    }

    let accounts_json = serde_json::to_string(&accounts)
        .unwrap_or_else(|_| "[]".to_string());
    sqlx::query(
        r#"
        INSERT INTO action_snapshots (id, action_type, action_note, created_at, total_wealth, account_count, accounts_json)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
        "#,
    )
    .bind(format!("snap-{}", Uuid::new_v4()))
    .bind(action_type)
    .bind(action_note)
    .bind(Utc::now().to_rfc3339())
    .bind(total_wealth)
    .bind(accounts.len() as i64)
    .bind(accounts_json)
    .execute(pool)
    .await?;

    Ok(())
}

async fn seed_accounts_if_empty(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    let count: i64 = sqlx::query_scalar("SELECT COUNT(1) FROM accounts WHERE deleted_at IS NULL")
        .fetch_one(pool)
        .await?;
    if count > 0 {
        return Ok(());
    }

    let mut tx = pool.begin().await?;
    let seeds = vec![
        ("cmb", "招商银行", "工资卡", "1024", 86_520.35_f64, "asset"),
        ("icbc", "工商银行", "理财卡", "6688", 320_100.00_f64, "asset"),
        ("ccb", "建设银行", "储蓄卡", "8899", 128_600.20_f64, "asset"),
    ];
    for (id, name, alias, last4, balance, account_type) in seeds {
        sqlx::query(
            r#"INSERT INTO accounts (id, name, alias, last4, balance, account_type, deleted_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, NULL)"#,
        )
        .bind(id)
        .bind(name)
        .bind(alias)
        .bind(last4)
        .bind(balance)
        .bind(account_type)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

async fn get_accounts(State(pool): State<AppState>) -> impl IntoResponse {
    let rows = sqlx::query(
        "SELECT id, name, alias, last4, balance, account_type, deleted_at FROM accounts WHERE deleted_at IS NULL ORDER BY id",
    )
    .fetch_all(&pool)
    .await;

    match rows {
        Ok(data) => {
            let list = data
                .into_iter()
                .map(|row| Account {
                    id: row.get::<String, _>("id"),
                    name: row.get::<String, _>("name"),
                    alias: row.get::<String, _>("alias"),
                    last4: row.get::<String, _>("last4"),
                    balance: row.get::<f64, _>("balance"),
                    account_type: row.get::<String, _>("account_type"),
                    is_deleted: row.get::<Option<String>, _>("deleted_at").is_some(),
                })
                .collect::<Vec<_>>();
            (StatusCode::OK, Json(list)).into_response()
        }
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(Vec::<Account>::new()),
        )
            .into_response(),
    }
}

async fn create_account(
    State(pool): State<AppState>,
    Json(payload): Json<AccountUpsertRequest>,
) -> impl IntoResponse {
    if payload.name.trim().is_empty() || payload.alias.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(MessageResponse {
                success: false,
                message: "账户名称和别名不能为空".to_string(),
            }),
        )
            .into_response();
    }
    if payload.balance < 0.0 {
        return (
            StatusCode::BAD_REQUEST,
            Json(MessageResponse {
                success: false,
                message: "余额不能为负数".to_string(),
            }),
        )
            .into_response();
    }
    let account_type = payload.account_type.unwrap_or_else(|| "asset".to_string());
    if account_type != "asset" && account_type != "liability" {
        return (
            StatusCode::BAD_REQUEST,
            Json(MessageResponse {
                success: false,
                message: "账户类型必须是 asset 或 liability".to_string(),
            }),
        )
            .into_response();
    }

    let id = format!("acc-{}", Uuid::new_v4());
    let result = sqlx::query(
        r#"INSERT INTO accounts (id, name, alias, last4, balance, account_type, deleted_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, NULL)"#,
    )
    .bind(&id)
    .bind(payload.name.trim())
    .bind(payload.alias.trim())
    .bind(payload.last4.trim())
    .bind(payload.balance)
    .bind(account_type)
    .execute(&pool)
    .await;

    match result {
        Ok(_) => {
            if save_action_snapshot(&pool, "create_account", "新增账户").await.is_err() {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(MessageResponse {
                        success: false,
                        message: "账户创建成功，但快照备份失败".to_string(),
                    }),
                )
                    .into_response();
            }
            (
                StatusCode::OK,
                Json(MessageResponse {
                    success: true,
                    message: "账户创建成功".to_string(),
                }),
            )
                .into_response()
        }
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(MessageResponse {
                success: false,
                message: "账户创建失败".to_string(),
            }),
        )
            .into_response(),
    }
}

async fn update_account(
    State(pool): State<AppState>,
    Path(account_id): Path<String>,
    Json(payload): Json<AccountUpsertRequest>,
) -> impl IntoResponse {
    if payload.name.trim().is_empty() || payload.alias.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(MessageResponse {
                success: false,
                message: "账户名称和别名不能为空".to_string(),
            }),
        )
            .into_response();
    }
    if payload.balance < 0.0 {
        return (
            StatusCode::BAD_REQUEST,
            Json(MessageResponse {
                success: false,
                message: "余额不能为负数".to_string(),
            }),
        )
            .into_response();
    }
    let account_type = payload.account_type.unwrap_or_else(|| "asset".to_string());
    if account_type != "asset" && account_type != "liability" {
        return (
            StatusCode::BAD_REQUEST,
            Json(MessageResponse {
                success: false,
                message: "账户类型必须是 asset 或 liability".to_string(),
            }),
        )
            .into_response();
    }

    let result = sqlx::query(
        r#"UPDATE accounts SET name = ?1, alias = ?2, last4 = ?3, balance = ?4, account_type = ?5 WHERE id = ?6 AND deleted_at IS NULL"#,
    )
    .bind(payload.name.trim())
    .bind(payload.alias.trim())
    .bind(payload.last4.trim())
    .bind(payload.balance)
    .bind(account_type)
    .bind(account_id)
    .execute(&pool)
    .await;

    match result {
        Ok(res) if res.rows_affected() > 0 => {
            if save_action_snapshot(&pool, "update_account", "编辑账户").await.is_err() {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(MessageResponse {
                        success: false,
                        message: "账户更新成功，但快照备份失败".to_string(),
                    }),
                )
                    .into_response();
            }
            (
                StatusCode::OK,
                Json(MessageResponse {
                    success: true,
                    message: "账户更新成功".to_string(),
                }),
            )
                .into_response()
        }
        Ok(_) => (
            StatusCode::NOT_FOUND,
            Json(MessageResponse {
                success: false,
                message: "账户不存在或已归档".to_string(),
            }),
        )
            .into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(MessageResponse {
                success: false,
                message: "账户更新失败".to_string(),
            }),
        )
            .into_response(),
    }
}

async fn delete_account(
    State(pool): State<AppState>,
    Path(account_id): Path<String>,
) -> impl IntoResponse {
    let result =
        sqlx::query("UPDATE accounts SET deleted_at = ?1 WHERE id = ?2 AND deleted_at IS NULL")
            .bind(Utc::now().to_rfc3339())
            .bind(account_id)
            .execute(&pool)
            .await;

    match result {
        Ok(res) if res.rows_affected() > 0 => {
            if save_action_snapshot(&pool, "archive_account", "归档账户").await.is_err() {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(MessageResponse {
                        success: false,
                        message: "账户归档成功，但快照备份失败".to_string(),
                    }),
                )
                    .into_response();
            }
            (
                StatusCode::OK,
                Json(MessageResponse {
                    success: true,
                    message: "账户已归档（软删除）".to_string(),
                }),
            )
                .into_response()
        }
        Ok(_) => (
            StatusCode::NOT_FOUND,
            Json(MessageResponse {
                success: false,
                message: "账户不存在或已归档".to_string(),
            }),
        )
            .into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(MessageResponse {
                success: false,
                message: "账户删除失败".to_string(),
            }),
        )
            .into_response(),
    }
}

async fn reset_all_balances(
    State(pool): State<AppState>,
    Json(payload): Json<ResetAllBalancesRequest>,
) -> impl IntoResponse {
    let note_input = payload.note.clone();
    let uniform_target_input = payload.target_balance;
    let account_balances_input = payload.account_balances;

    let mut tx = match pool.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(MessageResponse {
                    success: false,
                    message: "强制刷新失败".to_string(),
                }),
            )
                .into_response()
        }
    };

    let accounts = match sqlx::query(
        "SELECT id, balance FROM accounts WHERE deleted_at IS NULL AND account_type = 'asset' ORDER BY id",
    )
    .fetch_all(&mut *tx)
    .await
    {
        Ok(rows) => rows,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(MessageResponse {
                    success: false,
                    message: "强制刷新失败".to_string(),
                }),
            )
                .into_response()
        }
    };

    if accounts.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(MessageResponse {
                success: false,
                message: "暂无可重置的活跃账户".to_string(),
            }),
        )
            .into_response();
    }

    let balance_map = accounts
        .iter()
        .map(|row| (row.get::<String, _>("id"), row.get::<f64, _>("balance")))
        .collect::<std::collections::HashMap<_, _>>();

    let reset_targets = if let Some(items) = account_balances_input {
        if items.is_empty() {
            return (
                StatusCode::BAD_REQUEST,
                Json(MessageResponse {
                    success: false,
                    message: "请至少设置一个账户重置金额".to_string(),
                }),
            )
                .into_response();
        }
        let mut targets = Vec::new();
        for item in items {
            if item.target_balance < 0.0 {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(MessageResponse {
                        success: false,
                        message: "重置金额不能为负数".to_string(),
                    }),
                )
                    .into_response();
            }
            if !balance_map.contains_key(&item.account_id) {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(MessageResponse {
                        success: false,
                        message: "包含不存在或已归档的账户".to_string(),
                    }),
                )
                    .into_response();
            }
            targets.push((item.account_id, item.target_balance));
        }
        targets
    } else {
        let Some(uniform_target) = uniform_target_input else {
            return (
                StatusCode::BAD_REQUEST,
                Json(MessageResponse {
                    success: false,
                    message: "请提供重置金额".to_string(),
                }),
            )
                .into_response();
        };
        if uniform_target < 0.0 {
            return (
                StatusCode::BAD_REQUEST,
                Json(MessageResponse {
                    success: false,
                    message: "重置金额不能为负数".to_string(),
                }),
            )
                .into_response();
        }
        balance_map
            .keys()
            .cloned()
            .map(|id| (id, uniform_target))
            .collect::<Vec<_>>()
    };

    let note = note_input
        .as_ref()
        .map(|x| x.trim().to_string())
        .filter(|x| !x.is_empty())
        .unwrap_or_else(|| "强制刷新".to_string());

    for (account_id, target_balance) in reset_targets {
        let old_balance = match balance_map.get(&account_id) {
            Some(value) => *value,
            None => continue,
        };
        let transfer_id = format!("tx-{}", Uuid::new_v4());

        if sqlx::query("UPDATE accounts SET balance = ?1 WHERE id = ?2 AND deleted_at IS NULL")
            .bind(target_balance)
            .bind(&account_id)
            .execute(&mut *tx)
            .await
            .is_err()
        {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(MessageResponse {
                    success: false,
                    message: "强制刷新失败".to_string(),
                }),
            )
                .into_response();
        }

        if sqlx::query(
            r#"
            INSERT INTO transfers (
              id, from_account_id, to_account_id, event_type, amount, note, balance_after_from, balance_after_to, created_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
            "#,
        )
        .bind(transfer_id)
        .bind(&account_id)
        .bind(&account_id)
        .bind("force_refresh")
        .bind((target_balance - old_balance).abs())
        .bind(&note)
        .bind(old_balance)
        .bind(target_balance)
        .bind(Utc::now().to_rfc3339())
        .execute(&mut *tx)
        .await
        .is_err()
        {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(MessageResponse {
                    success: false,
                    message: "强制刷新失败".to_string(),
                }),
            )
                .into_response();
        }
    }

    if tx.commit().await.is_err() {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(MessageResponse {
                success: false,
                message: "强制刷新失败".to_string(),
            }),
        )
            .into_response();
    }
    if save_action_snapshot(&pool, "force_refresh", "强制刷新资产余额")
        .await
        .is_err()
    {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(MessageResponse {
                success: false,
                message: "强制刷新成功，但快照备份失败".to_string(),
            }),
        )
            .into_response();
    }

    (
        StatusCode::OK,
        Json(MessageResponse {
            success: true,
            message: "已强制刷新全部账户金额".to_string(),
        }),
    )
        .into_response()
}

async fn get_snapshots(
    State(pool): State<AppState>,
    Query(query): Query<SnapshotQuery>,
) -> impl IntoResponse {
    let page = query.page.unwrap_or(1).max(1);
    let page_size = query.page_size.unwrap_or(10).clamp(1, 100);
    let offset = (page - 1) * page_size;

    let total: i64 = sqlx::query_scalar("SELECT COUNT(1) FROM action_snapshots")
        .fetch_one(&pool)
        .await
        .unwrap_or(0);

    let rows = sqlx::query(
        r#"
        SELECT id, action_type, action_note, created_at, total_wealth, account_count, accounts_json
        FROM action_snapshots
        ORDER BY created_at DESC
        LIMIT ?1 OFFSET ?2
        "#,
    )
    .bind(page_size)
    .bind(offset)
    .fetch_all(&pool)
    .await;

    let Ok(rows) = rows else {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(SnapshotListResponse {
                items: vec![],
                total: 0,
                page,
                page_size,
            }),
        )
            .into_response();
    };

    let items = rows
        .into_iter()
        .map(|row| {
            let accounts_json = row.get::<String, _>("accounts_json");
            let accounts =
                serde_json::from_str::<Vec<SnapshotAccount>>(&accounts_json).unwrap_or_default();
            SnapshotRow {
                id: row.get::<String, _>("id"),
                action_type: row.get::<String, _>("action_type"),
                action_note: row.get::<String, _>("action_note"),
                created_at: row.get::<String, _>("created_at"),
                total_wealth: row.get::<f64, _>("total_wealth"),
                account_count: row.get::<i64, _>("account_count"),
                accounts,
            }
        })
        .collect::<Vec<_>>();

    (
        StatusCode::OK,
        Json(SnapshotListResponse {
            items,
            total,
            page,
            page_size,
        }),
    )
        .into_response()
}

async fn get_summary(State(pool): State<AppState>) -> impl IntoResponse {
    let total_wealth: f64 = sqlx::query_scalar(
        r#"
        SELECT COALESCE(SUM(
          CASE
            WHEN account_type = 'liability' THEN -balance
            ELSE balance
          END
        ), 0)
        FROM accounts
        WHERE deleted_at IS NULL
        "#,
    )
    .fetch_one(&pool)
    .await
    .unwrap_or(0.0);

    let since = (Utc::now() - Duration::days(30)).to_rfc3339();
    let monthly_flow: f64 = sqlx::query_scalar(
        r#"
        SELECT COALESCE(SUM(amount), 0)
        FROM transfers
        WHERE created_at >= ?1
          AND event_type = 'transfer'
        "#,
    )
    .bind(since)
    .fetch_one(&pool)
    .await
    .unwrap_or(0.0);

    let account_count: i64 =
        sqlx::query_scalar("SELECT COUNT(1) FROM accounts WHERE deleted_at IS NULL")
            .fetch_one(&pool)
            .await
            .unwrap_or(0);

    (
        StatusCode::OK,
        Json(SummaryResponse {
            total_wealth,
            monthly_flow,
            account_count: account_count as usize,
        }),
    )
        .into_response()
}

async fn get_report_overview(
    State(pool): State<AppState>,
    Query(query): Query<ReportQuery>,
) -> impl IntoResponse {
    let days = if query.period.as_deref() == Some("month") {
        30
    } else {
        7
    };
    let since = (Utc::now() - Duration::days(days)).to_rfc3339();

    let account_rows = sqlx::query(
        "SELECT id, name, alias, balance, account_type FROM accounts WHERE deleted_at IS NULL ORDER BY balance DESC",
    )
    .fetch_all(&pool)
    .await;
    let Ok(account_rows) = account_rows else {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ReportOverviewResponse {
                period_days: days,
                total_transfer_volume: 0.0,
                total_wealth: 0.0,
                account_count: 0,
                trend: vec![],
                account_stats: vec![],
            }),
        )
            .into_response();
    };

    let total_wealth = account_rows
        .iter()
        .map(|row| {
            let balance = row.get::<f64, _>("balance");
            let account_type = row.get::<String, _>("account_type");
            if account_type == "liability" {
                -balance
            } else {
                balance
            }
        })
        .sum::<f64>();

    let transfer_rows = sqlx::query(
        r#"
        SELECT id, from_account_id, to_account_id, amount, created_at
        FROM transfers
        WHERE created_at >= ?1
          AND event_type = 'transfer'
        ORDER BY created_at ASC
        "#,
    )
    .bind(since)
    .fetch_all(&pool)
    .await;
    let Ok(transfer_rows) = transfer_rows else {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ReportOverviewResponse {
                period_days: days,
                total_transfer_volume: 0.0,
                total_wealth,
                account_count: account_rows.len(),
                trend: vec![],
                account_stats: vec![],
            }),
        )
            .into_response();
    };

    let mut trend_map = std::collections::BTreeMap::<String, f64>::new();
    let mut inflow_map = std::collections::HashMap::<String, f64>::new();
    let mut outflow_map = std::collections::HashMap::<String, f64>::new();
    let mut total_transfer_volume = 0.0_f64;

    for row in transfer_rows {
        let created_at = row.get::<String, _>("created_at");
        let day = created_at.chars().take(10).collect::<String>();
        let amount = row.get::<f64, _>("amount");
        total_transfer_volume += amount;
        *trend_map.entry(day).or_insert(0.0) += amount;

        let from_account_id = row.get::<String, _>("from_account_id");
        let to_account_id = row.get::<String, _>("to_account_id");
        *outflow_map.entry(from_account_id).or_insert(0.0) += amount;
        *inflow_map.entry(to_account_id).or_insert(0.0) += amount;
    }

    let trend = trend_map
        .into_iter()
        .map(|(date, volume)| TrendPoint { date, volume })
        .collect::<Vec<_>>();

    let account_stats = account_rows
        .into_iter()
        .map(|row| {
            let id = row.get::<String, _>("id");
            let name = format!("{}·{}", row.get::<String, _>("name"), row.get::<String, _>("alias"));
            let balance = row.get::<f64, _>("balance");
            let account_type = row.get::<String, _>("account_type");
            let net_asset = if account_type == "liability" {
                -balance
            } else {
                balance
            };
            let inflow = *inflow_map.get(&id).unwrap_or(&0.0);
            let outflow = *outflow_map.get(&id).unwrap_or(&0.0);
            AccountReportRow {
                account_id: id,
                account_name: name,
                account_type,
                balance,
                balance_share: if total_wealth > 0.0 {
                    (net_asset / total_wealth) * 100.0
                } else {
                    0.0
                },
                period_inflow: inflow,
                period_outflow: outflow,
                net_change: inflow - outflow,
            }
        })
        .collect::<Vec<_>>();

    (
        StatusCode::OK,
        Json(ReportOverviewResponse {
            period_days: days,
            total_transfer_volume,
            total_wealth,
            account_count: account_stats.len(),
            trend,
            account_stats,
        }),
    )
        .into_response()
}

async fn create_transfer(
    State(pool): State<AppState>,
    Json(payload): Json<TransferRequest>,
) -> impl IntoResponse {
    if payload.from_account_id == payload.to_account_id {
        return (
            StatusCode::BAD_REQUEST,
            Json(MessageResponse {
                success: false,
                message: "转入与转出账户不能相同".to_string(),
            }),
        )
            .into_response();
    }
    if payload.amount <= 0.0 {
        return (
            StatusCode::BAD_REQUEST,
            Json(MessageResponse {
                success: false,
                message: "请输入有效金额".to_string(),
            }),
        )
            .into_response();
    }

    let mut tx = match pool.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(MessageResponse {
                    success: false,
                    message: "转账失败".to_string(),
                }),
            )
                .into_response()
        }
    };

    let from_balance: Option<f64> = sqlx::query_scalar(
        "SELECT balance FROM accounts WHERE id = ?1 AND deleted_at IS NULL AND account_type = 'asset'",
    )
    .bind(&payload.from_account_id)
    .fetch_optional(&mut *tx)
    .await
    .unwrap_or(None);
    let to_balance: Option<f64> = sqlx::query_scalar(
        "SELECT balance FROM accounts WHERE id = ?1 AND deleted_at IS NULL AND account_type = 'asset'",
    )
    .bind(&payload.to_account_id)
    .fetch_optional(&mut *tx)
    .await
    .unwrap_or(None);

    let Some(from_balance) = from_balance else {
        return (
            StatusCode::BAD_REQUEST,
            Json(MessageResponse {
                success: false,
                message: "转出账户不存在、已归档或不是资产账户".to_string(),
            }),
        )
            .into_response();
    };
    let Some(to_balance) = to_balance else {
        return (
            StatusCode::BAD_REQUEST,
            Json(MessageResponse {
                success: false,
                message: "转入账户不存在、已归档或不是资产账户".to_string(),
            }),
        )
            .into_response();
    };
    if from_balance < payload.amount {
        return (
            StatusCode::BAD_REQUEST,
            Json(MessageResponse {
                success: false,
                message: "转出余额不足，请调整金额".to_string(),
            }),
        )
            .into_response();
    }

    let new_from = from_balance - payload.amount;
    let new_to = to_balance + payload.amount;
    let now = Utc::now().to_rfc3339();
    let transfer_id = format!("tx-{}", Uuid::new_v4());

    if sqlx::query("UPDATE accounts SET balance = ?1 WHERE id = ?2 AND deleted_at IS NULL")
        .bind(new_from)
        .bind(&payload.from_account_id)
        .execute(&mut *tx)
        .await
        .is_err()
    {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(MessageResponse {
                success: false,
                message: "转账失败".to_string(),
            }),
        )
            .into_response();
    }

    if sqlx::query("UPDATE accounts SET balance = ?1 WHERE id = ?2 AND deleted_at IS NULL")
        .bind(new_to)
        .bind(&payload.to_account_id)
        .execute(&mut *tx)
        .await
        .is_err()
    {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(MessageResponse {
                success: false,
                message: "转账失败".to_string(),
            }),
        )
            .into_response();
    }

    if sqlx::query(
        r#"
        INSERT INTO transfers (
          id, from_account_id, to_account_id, event_type, amount, note, balance_after_from, balance_after_to, created_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
        "#,
    )
    .bind(transfer_id)
    .bind(&payload.from_account_id)
    .bind(&payload.to_account_id)
    .bind("transfer")
    .bind(payload.amount)
    .bind(
        payload
            .note
            .as_ref()
            .map(|x| x.trim().to_string())
            .filter(|x| !x.is_empty()),
    )
    .bind(new_from)
    .bind(new_to)
    .bind(now)
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(MessageResponse {
                success: false,
                message: "转账失败".to_string(),
            }),
        )
            .into_response();
    }

    if tx.commit().await.is_err() {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(MessageResponse {
                success: false,
                message: "转账失败".to_string(),
            }),
        )
            .into_response();
    }
    if save_action_snapshot(&pool, "transfer", "账户转账")
        .await
        .is_err()
    {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(MessageResponse {
                success: false,
                message: "转账成功，但快照备份失败".to_string(),
            }),
        )
            .into_response();
    }

    (
        StatusCode::OK,
        Json(MessageResponse {
            success: true,
            message: "转账成功，余额已自动更新".to_string(),
        }),
    )
        .into_response()
}

async fn get_transactions(
    State(pool): State<AppState>,
    Path(account_id): Path<String>,
    Query(query): Query<TxQuery>,
) -> impl IntoResponse {
    let exists: i64 =
        sqlx::query_scalar("SELECT COUNT(1) FROM accounts WHERE id = ?1 AND deleted_at IS NULL")
            .bind(&account_id)
            .fetch_one(&pool)
            .await
            .unwrap_or(0);
    if exists == 0 {
        return (StatusCode::NOT_FOUND, Json(Vec::<TxRow>::new())).into_response();
    }

    let period = query.period.unwrap_or_else(|| "week".to_string());
    let tx_type = query.r#type.unwrap_or_else(|| "all".to_string());
    let days = if period == "month" { 30 } else { 7 };
    let since = (Utc::now() - Duration::days(days)).to_rfc3339();

    let rows = sqlx::query(
        r#"
        SELECT
          t.id,
          t.from_account_id,
          t.to_account_id,
          t.event_type,
          t.amount,
          t.note,
          t.balance_after_from,
          t.balance_after_to,
          t.created_at,
          a_from.name AS from_name,
          a_from.alias AS from_alias,
          a_to.name AS to_name,
          a_to.alias AS to_alias
        FROM transfers t
        JOIN accounts a_from ON a_from.id = t.from_account_id
        JOIN accounts a_to ON a_to.id = t.to_account_id
        WHERE (t.from_account_id = ?1 OR t.to_account_id = ?1)
          AND t.created_at >= ?2
        ORDER BY t.created_at DESC
        "#,
    )
    .bind(&account_id)
    .bind(since)
    .fetch_all(&pool)
    .await;

    let Ok(db_rows) = rows else {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(Vec::<TxRow>::new()),
        )
            .into_response();
    };

    let mut list = Vec::new();
    for row in db_rows {
        let from_id = row.get::<String, _>("from_account_id");
        let to_id = row.get::<String, _>("to_account_id");
        let event_type = row.get::<String, _>("event_type");
        let is_in = to_id == account_id;
        let mode = if event_type == "force_refresh" {
            "force"
        } else if is_in {
            "in"
        } else {
            "out"
        };
        if tx_type != "all" && tx_type != mode {
            continue;
        }

        let counterparty = if event_type == "force_refresh" {
            "系统".to_string()
        } else if is_in {
            format!(
                "{}·{}",
                row.get::<String, _>("from_name"),
                row.get::<String, _>("from_alias")
            )
        } else {
            format!(
                "{}·{}",
                row.get::<String, _>("to_name"),
                row.get::<String, _>("to_alias")
            )
        };
        let created_at = row.get::<String, _>("created_at");
        let created_short = created_at.chars().take(16).collect::<String>();

        list.push(TxRow {
            id: row.get::<String, _>("id"),
            created_at: created_short,
            counterparty,
            r#type: if event_type == "force_refresh" {
                "强制刷新".to_string()
            } else if is_in {
                "转入".to_string()
            } else {
                "转出".to_string()
            },
            amount: if event_type == "force_refresh" {
                row.get::<f64, _>("balance_after_to") - row.get::<f64, _>("balance_after_from")
            } else if is_in {
                row.get::<f64, _>("amount")
            } else {
                -row.get::<f64, _>("amount")
            },
            note: row
                .get::<Option<String>, _>("note")
                .unwrap_or_else(|| "-".to_string()),
            balance_after: if is_in {
                row.get::<f64, _>("balance_after_to")
            } else {
                row.get::<f64, _>("balance_after_from")
            },
        });
    }

    (StatusCode::OK, Json(list)).into_response()
}
