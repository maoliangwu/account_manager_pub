# 财富管理原型（React + Ant Design + Rust + SQLite）

## 项目结构

- `src/`：前端原型（Vite + React + Ant Design）
- `backend/`：Rust 后端（Axum）

## 运行步骤

### 1) 启动 Rust 后端

```bash
cd backend
cargo run
```

后端默认地址：`http://0.0.0.0:3000`（本机访问可用 `http://127.0.0.1:3000`）
SQLite 文件：`backend/data/wealth.db`（从 `backend` 目录启动时为 `data/wealth.db`）

### 2) 启动前端

```bash
npm install
npm run dev
```

前端通过 Vite 代理调用 `/api/*`，会转发到 Rust 后端。

## 已实现 API

- `GET /api/accounts`：账户列表
- `POST /api/accounts`：新增账户
- `PUT /api/accounts/:id`：编辑账户
- `DELETE /api/accounts/:id`：账户归档（软删除）
- `POST /api/accounts/reset-all`：强制重置余额（支持统一金额或按账户分别设置，写入“强制刷新”流水）
- `GET /api/summary`：财富总计与月度流动
- `POST /api/transfers`：账户间转账（事务保证 + 自动更新余额）
- `GET /api/accounts/:id/transactions?period=week|month&type=all|in|out`：按周/月和类型查询流水
- `GET /api/reports/overview?period=week|month`：报表总览（趋势、账户占比、净变化）
- `GET /api/snapshots?page=1&pageSize=10`：动作快照分页查询（每次动作后的全量账户快照）

## 说明

- 转账接口使用数据库事务，确保“扣款、入账、写流水”要么全部成功，要么全部失败。
- 流水返回 `balanceAfter`（操作后余额），用于前端直接展示。
- 强制重置会在每个账户流水里生成类型为 `强制刷新` 的记录。
- 账户删除采用软删除（归档），历史流水仍可追溯。
- 账户分为 `asset`（资产）和 `liability`（欠款）两类；欠款会对财富总计产生负向影响。
- 每次成功动作（新增/编辑/归档/转账/强制刷新）后会自动写入一条快照，可回查当时全量状态。
- SQLite 自动创建常用索引（账户状态、按时间查询流水、按账户+时间查询流水）。
