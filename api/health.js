// Minimal Vercel runtime probe. This does not claim a Bitcoin node is connected.
export default function handler(request, response) {
  response.setHeader("Cache-Control", "no-store, max-age=0");
  response.setHeader("Content-Type", "application/json; charset=utf-8");
  response.setHeader("X-Content-Type-Options", "nosniff");

  if (request.method !== "GET" && request.method !== "HEAD") {
    response.setHeader("Allow", "GET, HEAD");
    return response.status(405).json({ status: "method_not_allowed" });
  }

  return response.status(200).json({
    status: "ok",
    service: "bitcoin-lab-web",
    version: "0.1.0",
    commit: process.env.VERCEL_GIT_COMMIT_SHA ?? "local",
    deployment: process.env.VERCEL_URL ?? "local",
    capabilities: {
      webInterface: true,
      liveBitcoinRpcConfigured: Boolean(process.env.BITCOIN_RPC_URL && process.env.BITCOIN_RPC_USER && process.env.BITCOIN_RPC_PASSWORD),
      nativeLightning: false
    }
  });
}
