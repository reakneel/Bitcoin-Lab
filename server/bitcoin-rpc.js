const RPC_TIMEOUT_MS = 8000;

export class RpcError extends Error {
  constructor(message, code = "rpc_unavailable") {
    super(message);
    this.code = code;
  }
}

function config() {
  const { BITCOIN_RPC_URL, BITCOIN_RPC_USER, BITCOIN_RPC_PASSWORD } = process.env;
  if (!BITCOIN_RPC_URL) {
    throw new RpcError("Bitcoin RPC URL is not configured.", "rpc_not_configured");
  }

  let url;
  try {
    url = new URL(BITCOIN_RPC_URL);
  } catch {
    throw new RpcError("Bitcoin RPC URL is invalid.", "rpc_misconfigured");
  }
  if (url.protocol !== "https:" && !(url.protocol === "http:" && ["localhost", "127.0.0.1"].includes(url.hostname))) {
    throw new RpcError("Bitcoin RPC gateway must use HTTPS.", "rpc_misconfigured");
  }

  const hasUser = Boolean(BITCOIN_RPC_USER);
  const hasPassword = Boolean(BITCOIN_RPC_PASSWORD);
  if (hasUser !== hasPassword) {
    throw new RpcError("Set both Bitcoin RPC username and password, or leave both unset for URL-token authentication.", "rpc_misconfigured");
  }

  const headers = { "content-type": "application/json" };
  if (hasUser) {
    headers.authorization = "Basic " + Buffer.from(BITCOIN_RPC_USER + ":" + BITCOIN_RPC_PASSWORD).toString("base64");
  }

  // QuickNode's Bitcoin gateway documents JSON-RPC 2.0; Bitcoin Core's
  // self-hosted RPC interface continues to use JSON-RPC 1.0.
  const jsonRpcVersion = url.hostname.endsWith(".quiknode.pro") ? "2.0" : "1.0";
  return { url: BITCOIN_RPC_URL, headers, jsonRpcVersion };
}

export async function callBitcoinRpc(method, params = []) {
  const settings = config();
  const controller = new AbortController();
  const timeout = setTimeout(() => controller.abort(), RPC_TIMEOUT_MS);
  try {
    const response = await fetch(settings.url, {
      method: "POST",
      headers: settings.headers,
      body: JSON.stringify({ jsonrpc: settings.jsonRpcVersion, id: method, method, params }),
      signal: controller.signal
    });
    if (!response.ok) {
      const code = response.status === 401 || response.status === 403 ? "rpc_auth_failed" : "rpc_http_error";
      throw new RpcError(`Bitcoin RPC gateway returned HTTP ${response.status}.`, code);
    }
    const payload = await response.json();
    if (payload.error) {
      const error = new RpcError("Bitcoin RPC could not complete the requested lookup.", "rpc_method_failed");
      error.rpcCode = payload.error.code;
      throw error;
    }
    return payload.result;
  } catch (error) {
    if (error?.name === "AbortError") throw new RpcError("Bitcoin RPC timed out.", "rpc_timeout");
    if (error instanceof RpcError) throw error;
    throw new RpcError("Bitcoin RPC gateway is unavailable.");
  } finally {
    clearTimeout(timeout);
  }
}

export function sendJson(response, status, body) {
  response.status(status).json(body);
}

export function handleRpcError(response, error) {
  const code = error?.code || "rpc_unavailable";
  const status = code === "rpc_not_configured" || code === "rpc_misconfigured"
    ? 503
    : code === "rpc_timeout" ? 504 : 502;
  return sendJson(response, status, { status: "error", code, message: error.message });
}
