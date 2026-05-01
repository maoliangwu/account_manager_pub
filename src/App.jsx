import { useEffect, useMemo, useState } from "react";
import {
  App as AntdApp,
  Button,
  Card,
  Col,
  Drawer,
  Form,
  Input,
  InputNumber,
  Layout,
  Modal,
  Popconfirm,
  Row,
  Segmented,
  Select,
  Space,
  Statistic,
  Table,
  Tabs,
  Tag,
  Tooltip,
  Typography,
} from "antd";
import {
  ArrowDownOutlined,
  ArrowUpOutlined,
  BankOutlined,
  BarChartOutlined,
  DashboardOutlined,
  PlusOutlined,
  SwapOutlined,
  TransactionOutlined,
} from "@ant-design/icons";
import {
  createAccount,
  createTransfer,
  deleteAccount,
  fetchAccounts,
  fetchReportOverview,
  fetchSnapshots,
  fetchSummary,
  fetchTransactions,
  resetAllBalances,
  updateAccount,
} from "./api";

const { Header, Content } = Layout;
const { Title, Text } = Typography;

function currency(value) {
  return `¥${Number(value || 0).toLocaleString("zh-CN", {
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  })}`;
}

function App() {
  const { message } = AntdApp.useApp();
  const [activeMenu, setActiveMenu] = useState("dashboard");
  const [accounts, setAccounts] = useState([]);
  const [summary, setSummary] = useState({
    totalWealth: 0,
    monthlyFlow: 0,
    accountCount: 0,
  });
  const [records, setRecords] = useState([]);
  const [selectedAccountId, setSelectedAccountId] = useState();
  const [period, setPeriod] = useState("week");
  const [typeFilter, setTypeFilter] = useState("all");
  const [reportPeriod, setReportPeriod] = useState("week");
  const [reportData, setReportData] = useState({
    periodDays: 7,
    totalTransferVolume: 0,
    totalWealth: 0,
    accountCount: 0,
    trend: [],
    accountStats: [],
  });
  const [snapshots, setSnapshots] = useState([]);
  const [snapshotTotal, setSnapshotTotal] = useState(0);
  const [snapshotPage, setSnapshotPage] = useState(1);
  const [snapshotPageSize, setSnapshotPageSize] = useState(10);
  const [snapshotLoading, setSnapshotLoading] = useState(false);
  const [activeSnapshot, setActiveSnapshot] = useState(null);

  const [transferModalOpen, setTransferModalOpen] = useState(false);
  const [accountModalOpen, setAccountModalOpen] = useState(false);
  const [resetModalOpen, setResetModalOpen] = useState(false);
  const [resetMode, setResetMode] = useState("uniform");
  const [resetAccountBalances, setResetAccountBalances] = useState([]);
  const [editingAccount, setEditingAccount] = useState(null);
  const [loading, setLoading] = useState(false);
  const [tableLoading, setTableLoading] = useState(false);
  const [submittingTransfer, setSubmittingTransfer] = useState(false);
  const [submittingAccount, setSubmittingAccount] = useState(false);
  const [submittingReset, setSubmittingReset] = useState(false);
  const [reportLoading, setReportLoading] = useState(false);
  const [flowPageSize, setFlowPageSize] = useState(10);
  const [accountPageSize, setAccountPageSize] = useState(10);
  const [transferForm] = Form.useForm();
  const [accountForm] = Form.useForm();
  const [resetForm] = Form.useForm();

  const selectedAccount = useMemo(
    () => accounts.find((account) => account.id === selectedAccountId),
    [accounts, selectedAccountId]
  );

  const assetAccounts = useMemo(
    () => accounts.filter((account) => account.accountType !== "liability"),
    [accounts]
  );

  const liabilityAccounts = useMemo(
    () => accounts.filter((account) => account.accountType === "liability"),
    [accounts]
  );

  const accountOptions = useMemo(
    () =>
      assetAccounts.map((item) => ({
        label: `${item.name}·${item.alias}（尾号${item.last4}）`,
        value: item.id,
      })),
    [assetAccounts]
  );

  const loadDashboard = async () => {
    setLoading(true);
    try {
      const [accountData, summaryData] = await Promise.all([fetchAccounts(), fetchSummary()]);
      setAccounts(accountData);
      setSummary(summaryData);
      if (accountData.length === 0) {
        setSelectedAccountId(undefined);
      } else if (!selectedAccountId || !accountData.some((x) => x.id === selectedAccountId)) {
        const preferred = accountData.find((item) => item.accountType !== "liability");
        setSelectedAccountId((preferred || accountData[0]).id);
      }
    } catch (error) {
      message.error(error.message || "加载账户数据失败");
    } finally {
      setLoading(false);
    }
  };

  const loadTransactions = async (accountId, periodValue, typeValue) => {
    if (!accountId) {
      setRecords([]);
      return;
    }
    setTableLoading(true);
    try {
      const typeParam =
        typeValue === "all"
          ? "all"
          : typeValue === "转入"
            ? "in"
            : typeValue === "转出"
              ? "out"
              : "force";
      const rows = await fetchTransactions(accountId, periodValue, typeParam);
      setRecords(rows);
    } catch (error) {
      message.error(error.message || "加载流水失败");
      setRecords([]);
    } finally {
      setTableLoading(false);
    }
  };

  const loadReport = async (periodValue) => {
    setReportLoading(true);
    try {
      const report = await fetchReportOverview(periodValue);
      setReportData(report);
    } catch (error) {
      message.error(error.message || "加载报表失败");
      setReportData({
        periodDays: periodValue === "month" ? 30 : 7,
        totalTransferVolume: 0,
        totalWealth: 0,
        accountCount: 0,
        trend: [],
        accountStats: [],
      });
    } finally {
      setReportLoading(false);
    }
  };

  const loadSnapshots = async (page, pageSize) => {
    setSnapshotLoading(true);
    try {
      const result = await fetchSnapshots(page, pageSize);
      setSnapshots(result.items || []);
      setSnapshotTotal(result.total || 0);
    } catch (error) {
      message.error(error.message || "加载快照失败");
      setSnapshots([]);
      setSnapshotTotal(0);
    } finally {
      setSnapshotLoading(false);
    }
  };

  useEffect(() => {
    loadDashboard();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  useEffect(() => {
    loadTransactions(selectedAccountId, period, typeFilter);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [selectedAccountId, period, typeFilter]);

  useEffect(() => {
    if (activeMenu === "reports") {
      loadReport(reportPeriod);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [activeMenu, reportPeriod]);

  useEffect(() => {
    if (activeMenu === "snapshots") {
      loadSnapshots(snapshotPage, snapshotPageSize);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [activeMenu, snapshotPage, snapshotPageSize]);

  const openTransferModal = (mode, accountId) => {
    if (assetAccounts.length < 2) {
      message.warning("至少需要两个账户才可以转账");
      return;
    }
    const other = assetAccounts.find((item) => item.id !== accountId);
    const preset =
      mode === "out"
        ? { fromAccountId: accountId, toAccountId: other?.id }
        : { fromAccountId: other?.id, toAccountId: accountId };
    transferForm.setFieldsValue({
      ...preset,
      amount: null,
      note: "",
    });
    setTransferModalOpen(true);
  };

  const handleTransfer = async () => {
    const values = await transferForm.validateFields();
    setSubmittingTransfer(true);
    try {
      const result = await createTransfer({
        fromAccountId: values.fromAccountId,
        toAccountId: values.toAccountId,
        amount: values.amount,
        note: values.note,
      });
      setTransferModalOpen(false);
      transferForm.resetFields();
      await loadDashboard();
      await loadTransactions(selectedAccountId, period, typeFilter);
      message.success(result.message || "转账成功，余额已自动更新");
    } catch (error) {
      message.error(error.message || "转账失败");
    } finally {
      setSubmittingTransfer(false);
    }
  };

  const openCreateAccount = () => {
    setEditingAccount(null);
    accountForm.setFieldsValue({
      accountType: "asset",
      name: "",
      alias: "",
      last4: "",
      balance: 0,
    });
    setAccountModalOpen(true);
  };

  const openEditAccount = (account) => {
    setEditingAccount(account);
    accountForm.setFieldsValue({
      accountType: account.accountType || "asset",
      name: account.name,
      alias: account.alias,
      last4: account.last4,
      balance: account.balance,
    });
    setAccountModalOpen(true);
  };

  const handleSubmitAccount = async () => {
    const values = await accountForm.validateFields();
    setSubmittingAccount(true);
    try {
      if (editingAccount) {
        await updateAccount(editingAccount.id, values);
        message.success("账户更新成功");
      } else {
        await createAccount(values);
        message.success("账户创建成功");
      }
      setAccountModalOpen(false);
      accountForm.resetFields();
      await loadDashboard();
    } catch (error) {
      message.error(error.message || "账户操作失败");
    } finally {
      setSubmittingAccount(false);
    }
  };

  const handleDeleteAccount = async (accountId) => {
    try {
      const result = await deleteAccount(accountId);
      message.success(result.message || "账户已归档");
      await loadDashboard();
    } catch (error) {
      message.error(error.message || "账户删除失败");
    }
  };

  const openResetAllModal = () => {
    setResetMode("uniform");
    setResetAccountBalances(
      assetAccounts.map((account) => ({
        accountId: account.id,
        accountName: `${account.name}·${account.alias}`,
        targetBalance: Number(account.balance || 0),
      }))
    );
    resetForm.setFieldsValue({
      targetBalance: 0,
      note: "强制刷新",
    });
    setResetModalOpen(true);
  };

  const handleResetAllBalances = async () => {
    const values = await resetForm.validateFields();
    setSubmittingReset(true);
    try {
      let payload;
      if (resetMode === "uniform") {
        payload = {
          targetBalance: values.targetBalance,
          note: values.note,
        };
      } else {
        if (resetAccountBalances.length === 0) {
          message.error("没有可重置的账户");
          setSubmittingReset(false);
          return;
        }
        const hasInvalid = resetAccountBalances.some(
          (item) => item.targetBalance === "" || Number(item.targetBalance) < 0 || Number.isNaN(Number(item.targetBalance))
        );
        if (hasInvalid) {
          message.error("请为每个账户填写不小于 0 的金额");
          setSubmittingReset(false);
          return;
        }
        payload = {
          note: values.note,
          accountBalances: resetAccountBalances.map((item) => ({
            accountId: item.accountId,
            targetBalance: Number(item.targetBalance),
          })),
        };
      }

      const result = await resetAllBalances({
        ...payload,
      });
      setResetModalOpen(false);
      resetForm.resetFields();
      await loadDashboard();
      await loadTransactions(selectedAccountId, period, typeFilter);
      if (activeMenu === "reports") {
        await loadReport(reportPeriod);
      }
      message.success(result.message || "已强制刷新全部账户金额");
    } catch (error) {
      message.error(error.message || "强制刷新失败");
    } finally {
      setSubmittingReset(false);
    }
  };

  const updateResetAccountValue = (accountId, value) => {
    setResetAccountBalances((prev) =>
      prev.map((item) =>
        item.accountId === accountId ? { ...item, targetBalance: value ?? 0 } : item
      )
    );
  };

  const flowColumns = [
    { title: "时间", dataIndex: "createdAt", key: "createdAt", width: 180 },
    { title: "对方账户", dataIndex: "counterparty", key: "counterparty" },
    {
      title: "类型",
      dataIndex: "type",
      key: "type",
      width: 100,
      render: (value) =>
        value === "转入" ? (
          <Tag color="green">转入</Tag>
        ) : value === "转出" ? (
          <Tag color="red">转出</Tag>
        ) : (
          <Tag color="purple">强制刷新</Tag>
        ),
    },
    {
      title: "金额",
      dataIndex: "amount",
      key: "amount",
      width: 140,
      render: (value) => (
        <Text type={value >= 0 ? "success" : "danger"}>
          {value >= 0 ? "+" : ""}
          {currency(value)}
        </Text>
      ),
    },
    {
      title: "操作后余额",
      dataIndex: "balanceAfter",
      key: "balanceAfter",
      width: 160,
      render: (value) => currency(value),
    },
    { title: "备注", dataIndex: "note", key: "note", width: 180 },
  ];

  const accountColumns = [
    {
      title: "类型",
      dataIndex: "accountType",
      key: "accountType",
      render: (value) =>
        value === "liability" ? <Tag color="volcano">欠款</Tag> : <Tag color="blue">资产</Tag>,
    },
    { title: "银行", dataIndex: "name", key: "name" },
    { title: "别名", dataIndex: "alias", key: "alias" },
    { title: "尾号", dataIndex: "last4", key: "last4" },
    {
      title: "金额",
      dataIndex: "balance",
      key: "balance",
      render: (value, row) =>
        row.accountType === "liability" ? <Text type="danger">{currency(value)}</Text> : currency(value),
    },
    {
      title: "操作",
      key: "actions",
      render: (_, row) => (
        <Space>
          <Button type="link" onClick={() => openEditAccount(row)}>
            编辑
          </Button>
          <Popconfirm
            title="确认归档该账户？"
            description="归档后将不再出现在可选账户中"
            okText="归档"
            cancelText="取消"
            onConfirm={() => handleDeleteAccount(row.id)}
          >
            <Button type="link" danger>
              归档
            </Button>
          </Popconfirm>
        </Space>
      ),
    },
  ];

  const reportColumns = [
    { title: "账户", dataIndex: "accountName", key: "accountName" },
    {
      title: "类别",
      dataIndex: "accountType",
      key: "accountType",
      render: (value) =>
        value === "liability" ? <Tag color="volcano">欠款</Tag> : <Tag color="blue">资产</Tag>,
    },
    {
      title: "余额占比",
      dataIndex: "balanceShare",
      key: "balanceShare",
      width: 260,
      render: (value) => (
        <div className="share-cell">
          <div className="share-bar-bg">
            <div className="share-bar" style={{ width: `${Math.min(value || 0, 100)}%` }} />
          </div>
          <span>{(value || 0).toFixed(1)}%</span>
        </div>
      ),
    },
    {
      title: "期间转入",
      dataIndex: "periodInflow",
      key: "periodInflow",
      render: (value) => <Text type="success">{`+${currency(value)}`}</Text>,
    },
    {
      title: "期间转出",
      dataIndex: "periodOutflow",
      key: "periodOutflow",
      render: (value) => <Text type="danger">{`-${currency(value)}`}</Text>,
    },
    {
      title: "净变化",
      dataIndex: "netChange",
      key: "netChange",
      render: (value) => (
        <Text type={value >= 0 ? "success" : "danger"}>
          {value >= 0 ? "+" : ""}
          {currency(value)}
        </Text>
      ),
    },
  ];

  const maxTrendVolume = useMemo(
    () => reportData.trend.reduce((max, item) => Math.max(max, item.volume || 0), 0),
    [reportData.trend]
  );

  const snapshotColumns = [
    { title: "动作时间", dataIndex: "createdAt", key: "createdAt", width: 190 },
    {
      title: "动作类型",
      dataIndex: "actionType",
      key: "actionType",
      width: 150,
      render: (value) => <Tag color="geekblue">{value}</Tag>,
    },
    { title: "动作说明", dataIndex: "actionNote", key: "actionNote" },
    {
      title: "动作后总资产",
      dataIndex: "totalWealth",
      key: "totalWealth",
      width: 170,
      render: (value) => currency(value),
    },
    {
      title: "账户数量",
      dataIndex: "accountCount",
      key: "accountCount",
      width: 110,
      render: (value) => `${value} 个`,
    },
    {
      title: "操作",
      key: "action",
      width: 120,
      render: (_, row) => (
        <Button type="link" onClick={() => setActiveSnapshot(row)}>
          查看快照
        </Button>
      ),
    },
  ];

  const snapshotAccountColumns = [
    { title: "账户", dataIndex: "name", key: "name", render: (_, row) => `${row.name}·${row.alias}` },
    {
      title: "类型",
      dataIndex: "accountType",
      key: "accountType",
      width: 120,
      render: (value) => (value === "liability" ? <Tag color="volcano">欠款</Tag> : <Tag color="blue">资产</Tag>),
    },
    { title: "尾号/标识", dataIndex: "last4", key: "last4", width: 140 },
    {
      title: "金额",
      dataIndex: "balance",
      key: "balance",
      width: 160,
      render: (value, row) =>
        row.accountType === "liability" ? <Text type="danger">{currency(value)}</Text> : currency(value),
    },
    {
      title: "状态",
      dataIndex: "deletedAt",
      key: "deletedAt",
      width: 100,
      render: (value) => (value ? <Tag>已归档</Tag> : <Tag color="success">活跃</Tag>),
    },
  ];

  return (
    <Layout className="page">
      <Header className="header">我的财富管家</Header>
      <Content className="content">
          {activeMenu === "dashboard" ? (
            <>
              <Card className="wealth-card" loading={loading}>
                <Row justify="space-between" align="middle">
                  <Col>
                    <Text className="muted">财富总计</Text>
                    <Title level={1} className="wealth-value">
                      {currency(summary.totalWealth)}
                    </Title>
                    <Space>
                      <Tag color="green">实时计算</Tag>
                      <Text>本月资金流动 {currency(summary.monthlyFlow)}</Text>
                    </Space>
                  </Col>
                  <Col>
                    <Statistic title="账户数量" value={summary.accountCount} suffix="个" />
                  </Col>
                </Row>
              </Card>

              <Row gutter={[12, 12]} className="account-list">
                {assetAccounts.map((account) => (
                  <Col span={12} key={account.id}>
                    <Card
                      title={`${account.name}·${account.alias}`}
                      size="small"
                      className="account-card"
                    >
                      <Title level={4} style={{ marginBottom: 2 }}>{currency(account.balance)}</Title>
                      {account.last4 ? <Text type="secondary" style={{ fontSize: 11 }}>尾号 {account.last4}</Text> : null}
                      <div style={{ marginTop: 8, display: "flex", gap: 6, flexWrap: "wrap" }}>
                        <Button
                          type="primary"
                          size="small"
                          icon={<ArrowDownOutlined />}
                          onClick={() => openTransferModal("in", account.id)}
                        >
                          转入
                        </Button>
                        <Button
                          size="small"
                          icon={<ArrowUpOutlined />}
                          onClick={() => openTransferModal("out", account.id)}
                        >
                          转出
                        </Button>
                        <Button
                          type="link"
                          size="small"
                          onClick={() => {
                            setSelectedAccountId(account.id);
                            setActiveMenu("dashboard");
                          }}
                        >
                          流水
                        </Button>
                      </div>
                    </Card>
                  </Col>
                ))}
              </Row>

              <Card className="record-card">
                <Row justify="space-between" align="middle" gutter={[16, 16]}>
                  <Col>
                    <Title level={4} style={{ marginBottom: 0 }}>
                      {selectedAccount
                        ? `${selectedAccount.name} · ${selectedAccount.alias} 的流水记录`
                        : "请选择账户查看流水"}
                    </Title>
                  </Col>
                  <Col>
                    <Space wrap>
                      <Select
                        value={selectedAccountId}
                        onChange={setSelectedAccountId}
                        options={accountOptions}
                        style={{ width: 260 }}
                        placeholder="选择账户"
                      />
                      <Segmented
                        options={[
                          { label: "按周", value: "week" },
                          { label: "按月", value: "month" },
                        ]}
                        value={period}
                        onChange={setPeriod}
                      />
                    </Space>
                  </Col>
                </Row>

                <Tabs
                  activeKey={typeFilter}
                  onChange={setTypeFilter}
                  items={[
                    { key: "all", label: "全部" },
                    { key: "转入", label: "转入" },
                    { key: "转出", label: "转出" },
                    { key: "强制刷新", label: "强制刷新" },
                  ]}
                />

                <Table
                  rowKey="id"
                  columns={flowColumns}
                  dataSource={records}
                  pagination={{
                    pageSize: flowPageSize,
                    showSizeChanger: true,
                    pageSizeOptions: ["5", "10", "20", "50"],
                    showTotal: (total) => `共 ${total} 条`,
                    onShowSizeChange: (_, size) => setFlowPageSize(size),
                  }}
                  locale={{ emptyText: "暂无交易记录" }}
                  loading={tableLoading}
                  rowClassName={(record) =>
                    record.type === "强制刷新" ? "flow-row-force" : ""
                  }
                />
              </Card>
            </>
          ) : activeMenu === "snapshots" ? (
            <Card title="动作快照查询">
              <Table
                rowKey="id"
                loading={snapshotLoading}
                columns={snapshotColumns}
                dataSource={snapshots}
                pagination={{
                  current: snapshotPage,
                  pageSize: snapshotPageSize,
                  total: snapshotTotal,
                  showSizeChanger: true,
                  pageSizeOptions: ["10", "20", "50"],
                  showTotal: (total) => `共 ${total} 条快照`,
                  onChange: (page, size) => {
                    setSnapshotPage(page);
                    setSnapshotPageSize(size);
                  },
                }}
              />
            </Card>
          ) : activeMenu === "accounts" ? (
            <Space direction="vertical" size={16} style={{ width: "100%" }}>
              <Card
                title="资产账户"
                extra={
                  <Space>
                    <Button danger onClick={openResetAllModal}>
                      强制重置资产余额
                    </Button>
                    <Button type="primary" icon={<PlusOutlined />} onClick={openCreateAccount}>
                      新增资产账户
                    </Button>
                  </Space>
                }
              >
                <Table
                  rowKey="id"
                  loading={loading}
                  columns={accountColumns}
                  dataSource={assetAccounts}
                  pagination={{
                    pageSize: accountPageSize,
                    showSizeChanger: true,
                    pageSizeOptions: ["5", "10", "20", "50"],
                    showTotal: (total) => `共 ${total} 条`,
                    onShowSizeChange: (_, size) => setAccountPageSize(size),
                  }}
                />
              </Card>

              <Card
                title="欠款记录（我欠别人）"
                extra={
                  <Button
                    type="primary"
                    icon={<PlusOutlined />}
                    onClick={() => {
                      openCreateAccount();
                      accountForm.setFieldValue("accountType", "liability");
                    }}
                  >
                    新增欠款记录
                  </Button>
                }
              >
                <Table
                  rowKey="id"
                  loading={loading}
                  columns={accountColumns}
                  dataSource={liabilityAccounts}
                  pagination={{
                    pageSize: accountPageSize,
                    showSizeChanger: true,
                    pageSizeOptions: ["5", "10", "20", "50"],
                    showTotal: (total) => `共 ${total} 条`,
                    onShowSizeChange: (_, size) => setAccountPageSize(size),
                  }}
                  locale={{ emptyText: "暂无欠款记录" }}
                />
              </Card>
            </Space>
          ) : (
            <Space direction="vertical" size={16} style={{ width: "100%" }}>
              <Card loading={reportLoading}>
                <Row justify="space-between" align="middle" gutter={[16, 16]}>
                  <Col>
                    <Title level={4} style={{ marginBottom: 0 }}>
                      资金流动报表
                    </Title>
                    <Text type="secondary">展示账户占比与净流入趋势</Text>
                  </Col>
                  <Col>
                    <Segmented
                      options={[
                        { label: "最近7天", value: "week" },
                        { label: "最近30天", value: "month" },
                      ]}
                      value={reportPeriod}
                      onChange={setReportPeriod}
                    />
                  </Col>
                </Row>
              </Card>

              <Row gutter={[16, 16]}>
                <Col span={8}>
                  <Card loading={reportLoading}>
                    <Statistic title="期间转账总额" value={reportData.totalTransferVolume} prefix="¥" precision={2} />
                  </Card>
                </Col>
                <Col span={8}>
                  <Card loading={reportLoading}>
                    <Statistic title="当前总资产" value={reportData.totalWealth} prefix="¥" precision={2} />
                  </Card>
                </Col>
                <Col span={8}>
                  <Card loading={reportLoading}>
                    <Statistic title="活跃账户数" value={reportData.accountCount} suffix="个" />
                  </Card>
                </Col>
              </Row>

              <Card title="日资金流动趋势（按转账金额）" loading={reportLoading}>
                <div className="trend-wrap">
                  {reportData.trend.length === 0 ? (
                    <Text type="secondary">当前周期暂无数据</Text>
                  ) : (
                    reportData.trend.map((item) => {
                      const ratio = maxTrendVolume > 0 ? (item.volume / maxTrendVolume) * 100 : 0;
                      return (
                        <Tooltip key={item.date} title={`${item.date}：${currency(item.volume)}`}>
                          <div className="trend-item">
                            <div className="trend-bar-bg">
                              <div className="trend-bar" style={{ height: `${Math.max(8, ratio)}%` }} />
                            </div>
                            <span className="trend-date">{item.date.slice(5)}</span>
                          </div>
                        </Tooltip>
                      );
                    })
                  )}
                </div>
              </Card>

              <Card title="账户占比与净流入" loading={reportLoading}>
                <Table
                  rowKey="accountId"
                  columns={reportColumns}
                  dataSource={reportData.accountStats}
                  pagination={false}
                  locale={{ emptyText: "暂无报表数据" }}
                />
              </Card>
            </Space>
          )}
        </Content>

      <Modal
        title={
          <Space>
            <SwapOutlined />
            账户间转账
          </Space>
        }
        open={transferModalOpen}
        onCancel={() => setTransferModalOpen(false)}
        onOk={handleTransfer}
        okText="确认转账"
        cancelText="取消"
        confirmLoading={submittingTransfer}
      >
        <Text type="secondary">提交后会自动更新转入/转出双方余额与流水</Text>
        <Form form={transferForm} layout="vertical" style={{ marginTop: 16 }}>
          <Form.Item
            label="转出账户"
            name="fromAccountId"
            rules={[{ required: true, message: "请选择转出账户" }]}
          >
            <Select options={accountOptions} placeholder="请选择转出账户" />
          </Form.Item>
          <Form.Item
            label="转入账户"
            name="toAccountId"
            rules={[{ required: true, message: "请选择转入账户" }]}
          >
            <Select options={accountOptions} placeholder="请选择转入账户" />
          </Form.Item>
          <Form.Item
            label="金额"
            name="amount"
            rules={[{ required: true, message: "请输入转账金额" }]}
          >
            <InputNumber
              min={0.01}
              precision={2}
              style={{ width: "100%" }}
              placeholder="请输入金额"
              prefix="¥"
            />
          </Form.Item>
          <Form.Item label="备注" name="note">
            <Input placeholder="选填，如：本月理财调拨" />
          </Form.Item>
        </Form>
      </Modal>

      <Drawer
        title="动作完成后快照"
        width={780}
        open={!!activeSnapshot}
        onClose={() => setActiveSnapshot(null)}
      >
        <Space direction="vertical" size={12} style={{ width: "100%" }}>
          <Text>动作类型：{activeSnapshot?.actionType || "-"}</Text>
          <Text>动作说明：{activeSnapshot?.actionNote || "-"}</Text>
          <Text>快照时间：{activeSnapshot?.createdAt || "-"}</Text>
          <Text>动作后总资产：{currency(activeSnapshot?.totalWealth || 0)}</Text>
          <Table
            rowKey="id"
            columns={snapshotAccountColumns}
            dataSource={activeSnapshot?.accounts || []}
            pagination={false}
            size="small"
          />
        </Space>
      </Drawer>

      <Modal
        title={editingAccount ? "编辑账户" : "新增账户"}
        open={accountModalOpen}
        onCancel={() => setAccountModalOpen(false)}
        onOk={handleSubmitAccount}
        okText={editingAccount ? "保存" : "创建"}
        cancelText="取消"
        confirmLoading={submittingAccount}
      >
        <Form form={accountForm} layout="vertical">
          <Form.Item label="账户类别" name="accountType" rules={[{ required: true, message: "请选择账户类别" }]}>
            <Select
              options={[
                { label: "资产账户", value: "asset" },
                { label: "欠款记录（我欠别人）", value: "liability" },
              ]}
            />
          </Form.Item>
          <Form.Item label="银行名称" name="name" rules={[{ required: true, message: "请输入银行名称" }]}>
            <Input placeholder="例如：招商银行" />
          </Form.Item>
          <Form.Item label="账户别名" name="alias" rules={[{ required: true, message: "请输入账户别名" }]}>
            <Input placeholder="例如：工资卡" />
          </Form.Item>
          <Form.Item label="尾号/标识" name="last4">
            <Input maxLength={16} placeholder="资产账户可填尾号，欠款记录可留空或填对象标识" />
          </Form.Item>
          <Form.Item
            label="初始余额"
            name="balance"
            rules={[{ required: true, message: "请输入初始余额" }]}
          >
            <InputNumber min={0} precision={2} style={{ width: "100%" }} prefix="¥" />
          </Form.Item>
        </Form>
      </Modal>

      <Modal
        title="强制重置全部余额"
        open={resetModalOpen}
        onCancel={() => setResetModalOpen(false)}
        onOk={handleResetAllBalances}
        okText="确认强制刷新"
        cancelText="取消"
        confirmLoading={submittingReset}
      >
        <Text type="warning">此操作会写入“强制刷新”流水，可在历史查询中追踪。</Text>
        <Form form={resetForm} layout="vertical" style={{ marginTop: 16 }}>
          <Form.Item label="重置方式">
            <Segmented
              block
              options={[
                { label: "统一金额", value: "uniform" },
                { label: "按账户分别设置", value: "custom" },
              ]}
              value={resetMode}
              onChange={setResetMode}
            />
          </Form.Item>
          {resetMode === "uniform" ? (
          <Form.Item
            label="统一重置金额"
            name="targetBalance"
            rules={[{ required: true, message: "请输入重置金额" }]}
          >
            <InputNumber min={0} precision={2} style={{ width: "100%" }} prefix="¥" />
          </Form.Item>
          ) : (
            <Form.Item label="为每个账户设置目标金额">
              <Space direction="vertical" style={{ width: "100%" }}>
                {resetAccountBalances.map((item) => (
                  <Row key={item.accountId} gutter={8} align="middle">
                    <Col span={14}>
                      <Text>{item.accountName}</Text>
                    </Col>
                    <Col span={10}>
                      <InputNumber
                        min={0}
                        precision={2}
                        style={{ width: "100%" }}
                        prefix="¥"
                        value={item.targetBalance}
                        onChange={(value) => updateResetAccountValue(item.accountId, value)}
                      />
                    </Col>
                  </Row>
                ))}
              </Space>
            </Form.Item>
          )}
          <Form.Item label="流水备注" name="note">
            <Input placeholder="例如：强制刷新" />
          </Form.Item>
        </Form>
      </Modal>

      <div className="bottom-nav">
        <button
          className={`nav-item ${activeMenu === "dashboard" ? "is-active" : ""}`}
          onClick={() => setActiveMenu("dashboard")}
        >
          <DashboardOutlined />
          <span>总览</span>
        </button>
        <button
          className={`nav-item ${activeMenu === "accounts" ? "is-active" : ""}`}
          onClick={() => setActiveMenu("accounts")}
        >
          <BankOutlined />
          <span>账户</span>
        </button>
        <button
          className={`nav-item ${activeMenu === "snapshots" ? "is-active" : ""}`}
          onClick={() => setActiveMenu("snapshots")}
        >
          <TransactionOutlined />
          <span>记录</span>
        </button>
        <button
          className={`nav-item ${activeMenu === "reports" ? "is-active" : ""}`}
          onClick={() => setActiveMenu("reports")}
        >
          <BarChartOutlined />
          <span>报表</span>
        </button>
      </div>
    </Layout>
  );
}

export default function WrappedApp() {
  return (
    <AntdApp>
      <App />
    </AntdApp>
  );
}
