import React, { useState } from "react";
import ReactDOM from "react-dom/client";
import { ConfigProvider } from "antd";
import zhCN from "antd/locale/zh_CN";
import App from "./App";
import LoginPage from "./LoginPage";
import "./styles.css";

function Root() {
  const [loggedIn, setLoggedIn] = useState(false);

  return (
    <ConfigProvider
      locale={zhCN}
      theme={{
        token: {
          colorPrimary: "#1677ff",
          borderRadius: 12,
        },
      }}
    >
      {loggedIn ? <App /> : <LoginPage onLogin={() => setLoggedIn(true)} />}
    </ConfigProvider>
  );
}

ReactDOM.createRoot(document.getElementById("root")).render(
  <React.StrictMode>
    <Root />
  </React.StrictMode>
);
