import { callBitcoinRpc, handleRpcError, sendJson } from "../server/bitcoin-rpc.js";
export default async function handler(request, response) {
  response.setHeader("Cache-Control", "no-store, max-age=0");
  response.setHeader("X-Content-Type-Options", "nosniff");
  if (request.method !== "GET") { response.setHeader("Allow", "GET"); return sendJson(response, 405, { status: "method_not_allowed" }); }
  const txid = request.query?.txid;
  if (typeof txid !== "string" || !/^[a-fA-F0-9]{64}$/.test(txid)) return sendJson(response, 400, { status: "error", code: "invalid_txid", message: "Provide a 64-character transaction ID." });
  try {
    const tx = await callBitcoinRpc("getrawtransaction", [txid.toLowerCase(), true]);
    return sendJson(response, 200, { status: "ok", txid: tx.txid, hash: tx.hash, size: tx.size, virtualSize: tx.vsize, weight: tx.weight, version: tx.version, lockTime: tx.locktime, confirmations: tx.confirmations ?? 0, blockHash: tx.blockhash || null, blockTime: tx.blocktime || null, inputs: (tx.vin || []).map(input => ({ txid: input.txid || null, vout: input.vout ?? null, sequence: input.sequence, coinbase: input.coinbase || null })), outputs: (tx.vout || []).map(output => ({ index: output.n, value: output.value, address: output.scriptPubKey?.address || output.scriptPubKey?.addresses?.[0] || null, type: output.scriptPubKey?.type || null })) });
  } catch (error) { return handleRpcError(response, error); }
}
