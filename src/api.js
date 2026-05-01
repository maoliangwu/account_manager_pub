const API_BASE = (import.meta.env.VITE_API_BASE || "").replace(/\/$/, "");

function apiUrl(path) {
  if (!path.startsWith("/")) return `${API_BASE}/${path}`;
  return API_BASE ? `${API_BASE}${path}` : path;
}

async function request(url, options) {
  const response = await fetch(apiUrl(url), {
    headers: { "Content-Type": "application/json" },
    ...options,
  });

  const raw = await response.text();
  let data = null;
  try {
    data = raw ? JSON.parse(raw) : null;
  } catch {
    data = null;
  }

  if (!response.ok) {
    const message = data?.message || raw || "请求失败";
    throw new Error(message);
  }
  return data ?? {};
}

export function fetchAccounts() {
  return request("/api/accounts");
}

export function createAccount(payload) {
  return request("/api/accounts", {
    method: "POST",
    body: JSON.stringify(payload),
  });
}

export function updateAccount(accountId, payload) {
  return request(`/api/accounts/${accountId}`, {
    method: "PUT",
    body: JSON.stringify(payload),
  });
}

export function deleteAccount(accountId) {
  return request(`/api/accounts/${accountId}`, {
    method: "DELETE",
  });
}

export function resetAllBalances(payload) {
  return request("/api/accounts/reset-all", {
    method: "POST",
    body: JSON.stringify(payload),
  });
}

export function fetchSummary() {
  return request("/api/summary");
}

export function fetchReportOverview(period) {
  const params = new URLSearchParams({ period });
  return request(`/api/reports/overview?${params.toString()}`);
}

export function fetchSnapshots(page = 1, pageSize = 10) {
  const params = new URLSearchParams({
    page: String(page),
    pageSize: String(pageSize),
  });
  return request(`/api/snapshots?${params.toString()}`);
}

export function createTransfer(payload) {
  return request("/api/transfers", {
    method: "POST",
    body: JSON.stringify(payload),
  });
}

export function fetchTransactions(accountId, period, type) {
  const params = new URLSearchParams({
    period,
    type,
  });
  return request(`/api/accounts/${accountId}/transactions?${params.toString()}`);
}
