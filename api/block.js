import { callBitcoinRpc, handleRpcError, sendJson } from "../server/bitcoin-rpc.js";
export default async function handler(request, response) {
  response.setHeader("Cache-Control", "no-store, max-age=0");
  response.setHeader("X-Content-Type-Options", "nosniff");
  if (request.method !== "GET") { response.setHeader("Allow", "GET"); return sendJson(response, 405, { status: "method_not_allowed" }); }
  const rawHeight = request.query?.height;
  if (typeof rawHeight !== "string" || !/^\d{1,9}$/.test(rawHeight)) return sendJson(response, 400, { status: "error", code: "invalid_height", message: "Provide a non-negative block height." });
  const height = Number(rawHeight);
  try {
    const chain = await callBitcoinRpc("getblockchaininfo");
    if (!Number.isSafeInteger(height) || height > chain.blocks) return sendJson(response, 404, { status: "error", code: "block_not_found", message: "The requested height is not available on the active chain." });
    const hash = await callBitcoinRpc("getblockhash", [height]), block = await callBitcoinRpc("getblock", [hash, 2]);
    return sendJson(response, 200, { status: "ok", height, hash: block.hash, confirmations: block.confirmations, time: block.time, medianTime: block.mediantime, size: block.size, weight: block.weight, difficulty: block.difficulty, nonce: block.nonce, version: block.version, transactionCount: Array.isArray(block.tx) ? block.tx.length : 0, transactions: Array.isArray(block.tx) ? block.tx.slice(0, 20).map(tx => tx.txid) : [], merkleRoot: block.merkleroot, previousBlockHash: block.previousblockhash || null });
  } catch (error) { return handleRpcError(response, error); }
}
