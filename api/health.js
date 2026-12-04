// Minimal Vercel runtime probe. RPC configured means URL/auth settings exist;
// only /api/node-status can confirm that the upstream endpoint actually responds.
export default function handler(request, response) {
  response.setHeader("Cache-Control", "no-store, max-age=0");
  response.setHeader("Content-Type", "application/json; charset=utf-8");
  response.setHeader("X-Content-Type-Options", "nosniff");

  if (request.method !== "GET" && request.method !== "HEAD") {
    response.setHeader("Allow", "GET, HEAD");
    return response.status(405).json({ status: "method_not_allowed" });
  }

  const hasUrl = Boolean(process.env.BITCOIN_RPC_URL);
  const hasUser = Boolean(process.env.BITCOIN_RPC_USER);
  const hasPassword = Boolean(process.env.BITCOIN_RPC_PASSWORD);
  const authPairValid = hasUser === hasPassword;

  return response.status(200).json({
    status: "ok",
    service: "bitcoin-lab-web",
    version: "0.1.0",
    commit: process.env.VERCEL_GIT_COMMIT_SHA ?? "local",
    deployment: process.env.VERCEL_URL ?? "local",
    capabilities: {
      webInterface: true,
      liveBitcoinRpcConfigured: hasUrl && authPairValid,
      rpcAuthentication: hasUser && hasPassword ? "basic" : "url-token-or-unauthenticated",
      nativeLightning: false
    }
  });
}
