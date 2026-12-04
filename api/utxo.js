import { callBitcoinRpc, handleRpcError, sendJson } from "../server/bitcoin-rpc.js";

const TXID_PATTERN = /^[a-fA-F0-9]{64}$/;
const MAX_VOUT = 0xffffffff;

export default async function handler(request, response) {
  response.setHeader("Cache-Control", "no-store, max-age=0");
  response.setHeader("X-Content-Type-Options", "nosniff");

  if (request.method !== "GET") {
    response.setHeader("Allow", "GET");
    return sendJson(response, 405, { status: "method_not_allowed" });
  }

  const { txid, vout: rawVout } = request.query || {};
  if (typeof txid !== "string" || !TXID_PATTERN.test(txid)) {
    return sendJson(response, 400, {
      status: "error",
      code: "invalid_txid",
      message: "Provide a 64-character transaction ID."
    });
  }
  if (typeof rawVout !== "string" || !/^\d{1,10}$/.test(rawVout)) {
    return sendJson(response, 400, {
      status: "error",
      code: "invalid_vout",
      message: "Provide a non-negative output index."
    });
  }

  const vout = Number(rawVout);
  if (!Number.isSafeInteger(vout) || vout > MAX_VOUT) {
    return sendJson(response, 400, {
      status: "error",
      code: "invalid_vout",
      message: "Output index is outside the supported range."
    });
  }

  try {
    const bestBlock = await callBitcoinRpc("getbestblockhash");
    const output = await callBitcoinRpc("gettxout", [txid.toLowerCase(), vout, true]);
    if (!output) {
      return sendJson(response, 404, {
        status: "not_found",
        code: "utxo_spent_or_unknown",
        message: "This output is spent, unknown, or unavailable in the current UTXO set.",
        txid: txid.toLowerCase(),
        vout
      });
    }

    const valueSats = Math.round(output.value * 100_000_000);
    const script = output.scriptPubKey || {};
    return sendJson(response, 200, {
      status: "ok",
      txid: txid.toLowerCase(),
      vout,
      bestBlock,
      confirmations: output.confirmations,
      coinbase: Boolean(output.coinbase),
      valueBtc: output.value,
      valueSats,
      scriptPubKey: {
        hex: script.hex || "",
        type: script.type || "unknown",
        address: script.address || script.addresses?.[0] || null,
        asm: script.asm || null
      }
    });
  } catch (error) {
    return handleRpcError(response, error);
  }
}
