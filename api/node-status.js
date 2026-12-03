const RPC_TIMEOUT_MS = 8000;

function json(response, status, body) {
  response.status(status).json(body);
}

function isAllowedRpcUrl(value) {
  try {
    const url = new URL(value);
    return url.protocol === "https:" ||
      (url.protocol === "http:" && ["localhost", "127.0.0.1"].includes(url.hostname));
  } catch {
    return false;
  }
}

async function rpc(url, authorization, method, params = []) {
  const controller = new AbortController();
  const timeout = setTimeout(() => controller.abort(), RPC_TIMEOUT_MS);
  try {
    const response = await fetch(url, {
      method: "POST",
      headers: {
        authorization,
        "content-type": "application/json"
      },
      body: JSON.stringify({ jsonrpc: "1.0", id: method, method, params }),
      signal: controller.signal
    });
    const payload = await response.json();
    if (!response.ok || payload.error) {
      throw new Error("Bitcoin Core RPC request failed");
    }
    return payload.result;
  } finally {
    clearTimeout(timeout);
  }
}

export default async function handler(request, response) {
  response.setHeader("Cache-Control", "no-store, max-age=0");
  response.setHeader("X-Content-Type-Options", "nosniff");

  if (request.method !== "GET") {
    response.setHeader("Allow", "GET");
    return json(response, 405, { status: "method_not_allowed" });
  }

  const { BITCOIN_RPC_URL, BITCOIN_RPC_USER, BITCOIN_RPC_PASSWORD } = process.env;
  if (!BITCOIN_RPC_URL || !BITCOIN_RPC_USER || !BITCOIN_RPC_PASSWORD) {
    return json(response, 503, {
      status: "not_configured",
      code: "rpc_not_configured",
      message: "Bitcoin Core RPC credentials are not configured on this deployment."
    });
  }
  if (!isAllowedRpcUrl(BITCOIN_RPC_URL)) {
    return json(response, 503, {
      status: "misconfigured",
      code: "rpc_url_must_use_https",
      message: "Configure an HTTPS Bitcoin Core RPC gateway. Plain HTTP is allowed only for localhost."
    });
  }

  const authorization = "Basic " + Buffer.from(
    BITCOIN_RPC_USER + ":" + BITCOIN_RPC_PASSWORD
  ).toString("base64");

  try {
    const [chain, network, mempool, peers] = await Promise.all([
      rpc(BITCOIN_RPC_URL, authorization, "getblockchaininfo"),
      rpc(BITCOIN_RPC_URL, authorization, "getnetworkinfo"),
      rpc(BITCOIN_RPC_URL, authorization, "getmempoolinfo"),
      rpc(BITCOIN_RPC_URL, authorization, "getpeerinfo")
    ]);

    return json(response, 200, {
      status: "connected",
      chain: chain.chain,
      blocks: chain.blocks,
      headers: chain.headers,
      bestBlockHash: chain.bestblockhash,
      verificationProgress: chain.verificationprogress,
      difficulty: chain.difficulty,
      connections: network.connections,
      version: network.subversion,
      mempoolTransactions: mempool.size,
      mempoolBytes: mempool.bytes,
      peers: Array.isArray(peers) ? peers.length : 0,
      sampledAt: new Date().toISOString()
    });
  } catch (error) {
    const timedOut = error?.name === "AbortError";
    return json(response, timedOut ? 504 : 502, {
      status: "unavailable",
      code: timedOut ? "rpc_timeout" : "rpc_unavailable",
      message: timedOut
        ? "Bitcoin Core RPC did not respond within 8 seconds."
        : "Unable to query Bitcoin Core. Check the private RPC gateway and credentials."
    });
  }
}
