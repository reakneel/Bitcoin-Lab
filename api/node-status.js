import { callBitcoinRpc, handleRpcError } from "../server/bitcoin-rpc.js";

export default async function handler(request, response) {
  response.setHeader("Cache-Control", "no-store, max-age=0");
  response.setHeader("X-Content-Type-Options", "nosniff");

  if (request.method !== "GET") {
    response.setHeader("Allow", "GET");
    return response.status(405).json({ status: "method_not_allowed" });
  }

  try {
    const [chain, network, mempool] = await Promise.all([
      callBitcoinRpc("getblockchaininfo"),
      callBitcoinRpc("getnetworkinfo"),
      callBitcoinRpc("getmempoolinfo")
    ]);

    return response.status(200).json({
      status: "connected",
      chain: chain.chain,
      blocks: chain.blocks,
      headers: chain.headers,
      bestBlockHash: chain.bestblockhash,
      verificationProgress: chain.verificationprogress,
      difficulty: chain.difficulty,
      connections: network.connections,
      peers: network.connections,
      version: network.subversion,
      mempoolTransactions: mempool.size,
      mempoolBytes: mempool.bytes,
      sampledAt: new Date().toISOString()
    });
  } catch (error) {
    return handleRpcError(response, error);
  }
}
