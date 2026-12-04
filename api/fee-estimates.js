import { callBitcoinRpc, handleRpcError, sendJson } from "../server/bitcoin-rpc.js";

const TARGETS = [2, 6, 12];

export default async function handler(request, response) {
  response.setHeader("Cache-Control", "no-store, max-age=0");
  response.setHeader("X-Content-Type-Options", "nosniff");
  if (request.method !== "GET") {
    response.setHeader("Allow", "GET");
    return sendJson(response, 405, { status: "method_not_allowed" });
  }

  try {
    const estimates = await Promise.all(TARGETS.map(async target => {
      const result = await callBitcoinRpc("estimatesmartfee", [target, "conservative"]);
      const feeRateBtcPerKvB = Number.isFinite(result?.feerate) ? result.feerate : null;
      return {
        targetBlocks: target,
        feeRateBtcPerKvB,
        feeRateSatPerVbyte: feeRateBtcPerKvB === null ? null : feeRateBtcPerKvB * 100000,
        errors: Array.isArray(result?.errors) ? result.errors : []
      };
    }));

    return sendJson(response, 200, {
      status: "ok",
      source: "bitcoin_rpc_estimatesmartfee",
      unit: "sat/vB",
      estimates,
      sampledAt: new Date().toISOString()
    });
  } catch (error) {
    return handleRpcError(response, error);
  }
}
