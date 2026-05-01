import { useState } from "react";
import { Button, Form, Input, Typography } from "antd";

const { Title, Text } = Typography;

export default function LoginPage({ onLogin }) {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");

  const handleLogin = (values) => {
    setLoading(true);
    setError("");
    setTimeout(() => {
      if (values.username === "admin" && values.password === "123456") {
        onLogin();
      } else {
        setError("用户名或密码错误");
        setLoading(false);
      }
    }, 600);
  };

  return (
    <div style={{
      minHeight: "100vh",
      background: "#f5f7fb",
      display: "flex",
      flexDirection: "column",
      alignItems: "center",
      justifyContent: "center",
      padding: "24px",
    }}>
      <div style={{
        width: "100%",
        maxWidth: 360,
        background: "#fff",
        borderRadius: 16,
        padding: "32px 24px",
        boxShadow: "0 4px 24px rgba(0,0,0,0.08)",
      }}>
        <div style={{
          textAlign: "center",
          marginBottom: 28,
          background: "linear-gradient(135deg, #1677ff, #6ea8ff)",
          borderRadius: 12,
          padding: "20px 0",
        }}>
          <Title level={3} style={{ color: "#fff", margin: 0 }}>我的财富管家</Title>
          <Text style={{ color: "rgba(255,255,255,0.85)", fontSize: 13 }}>账户管理系统</Text>
        </div>

        <Form layout="vertical" onFinish={handleLogin} requiredMark={false}>
          <Form.Item
            label="用户名"
            name="username"
            rules={[{ required: true, message: "请输入用户名" }]}
          >
            <Input placeholder="请输入用户名" size="large" />
          </Form.Item>
          <Form.Item
            label="密码"
            name="password"
            rules={[{ required: true, message: "请输入密码" }]}
          >
            <Input.Password placeholder="请输入密码" size="large" />
          </Form.Item>
          {error && (
            <div style={{ color: "#ff4d4f", marginBottom: 12, fontSize: 13 }}>{error}</div>
          )}
          <Form.Item style={{ marginBottom: 0 }}>
            <Button
              type="primary"
              htmlType="submit"
              size="large"
              loading={loading}
              block
              style={{ borderRadius: 8 }}
            >
              登录
            </Button>
          </Form.Item>
        </Form>

        <div style={{ textAlign: "center", marginTop: 16, color: "#9aa3b2", fontSize: 12 }}>
          默认账号 admin / 123456
        </div>
      </div>
    </div>
  );
}
