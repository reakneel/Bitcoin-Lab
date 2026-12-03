const RPC_TIMEOUT_MS = 8000;
export class RpcError extends Error {
  constructor(message, code = "rpc_unavailable") { super(message); this.code = code; }
}
function config() {
  const { BITCOIN_RPC_URL, BITCOIN_RPC_USER, BITCOIN_RPC_PASSWORD } = process.env;
  if (!BITCOIN_RPC_URL || !BITCOIN_RPC_USER || !BITCOIN_RPC_PASSWORD) throw new RpcError("Bitcoin Core RPC credentials are not configured.", "rpc_not_configured");
  let url;
  try { url = new URL(BITCOIN_RPC_URL); } catch { throw new RpcError("Bitcoin Core RPC URL is invalid.", "rpc_misconfigured"); }
  if (url.protocol !== "https:" && !(url.protocol === "http:" && ["localhost", "127.0.0.1"].includes(url.hostname))) throw new RpcError("Bitcoin Core RPC gateway must use HTTPS.", "rpc_misconfigured");
  return { url: BITCOIN_RPC_URL, authorization: "Basic " + Buffer.from(BITCOIN_RPC_USER + ":" + BITCOIN_RPC_PASSWORD).toString("base64") };
}
export async function callBitcoinRpc(method, params = []) {
  const settings = config(), controller = new AbortController(), timeout = setTimeout(() => controller.abort(), RPC_TIMEOUT_MS);
  try {
    const response = await fetch(settings.url, { method: "POST", headers: { authorization: settings.authorization, "content-type": "application/json" }, body: JSON.stringify({ jsonrpc: "1.0", id: method, method, params }), signal: controller.signal });
    if (!response.ok) throw new RpcError("Bitcoin Core RPC gateway rejected the request.");
    const payload = await response.json();
    if (payload.error) { const error = new RpcError("Bitcoin Core could not complete the requested lookup.", "rpc_method_failed"); error.rpcCode = payload.error.code; throw error; }
    return payload.result;
  } catch (error) {
    if (error?.name === "AbortError") throw new RpcError("Bitcoin Core RPC timed out.", "rpc_timeout");
    if (error instanceof RpcError) throw error;
    throw new RpcError("Bitcoin Core RPC gateway is unavailable.");
  } finally { clearTimeout(timeout); }
}
export function sendJson(response, status, body) { response.status(status).json(body); }
export function handleRpcError(response, error) {
  const code = error?.code || "rpc_unavailable";
  const status = code === "rpc_not_configured" || code === "rpc_misconfigured" ? 503 : code === "rpc_timeout" ? 504 : code === "rpc_method_failed" ? 404 : 502;
  return sendJson(response, status, { status: "error", code, message: error.message });
}
