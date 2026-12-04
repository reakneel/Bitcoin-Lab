import { afterEach, describe, expect, it, vi } from "vitest";
import handler from "../api/utxo.js";

function responseMock() {
  const headers = new Map();
  return {
    headers,
    statusCode: 200,
    body: undefined,
    setHeader(name, value) { headers.set(name, value); },
    status(code) { this.statusCode = code; return this; },
    json(body) { this.body = body; return this; }
  };
}
const txid = "a".repeat(64);

describe("GET /api/utxo", () => {
  afterEach(() => {
    vi.unstubAllEnvs();
    vi.unstubAllGlobals();
  });

  it("rejects malformed outpoints before making an RPC request", async () => {
    vi.stubEnv("BITCOIN_RPC_URL", "https://rpc.example.test/token/");
    const fetchMock = vi.fn();
    vi.stubGlobal("fetch", fetchMock);
    const response = responseMock();
    await handler({ method: "GET", query: { txid, vout: "-1" } }, response);
    expect(response.statusCode).toBe(400);
    expect(response.body.code).toBe("invalid_vout");
    expect(fetchMock).not.toHaveBeenCalled();
  });

  it("supports QuickNode URL-path token authentication and JSON-RPC 2.0", async () => {
    vi.stubEnv("BITCOIN_RPC_URL", "https://wild-compatible-rain.btc.quiknode.pro/test-token/");
    const fetchMock = vi.fn().mockResolvedValueOnce({
      ok: true,
      json: async () => ({ result: {
        bestblock: "b".repeat(64), value: 0.00123456, confirmations: 12, coinbase: false,
        scriptPubKey: { hex: "0014abcd", type: "witness_v0_keyhash", address: "bc1qexample" }
      }, error: null })
    });
    vi.stubGlobal("fetch", fetchMock);
    const response = responseMock();
    await handler({ method: "GET", query: { txid: txid.toUpperCase(), vout: "2" } }, response);
    expect(response.statusCode).toBe(200);
    expect(response.body.valueSats).toBe(123456);
    expect(response.body.txid).toBe(txid);
    expect(response.body.vout).toBe(2);
    expect(response.body.scriptPubKey.address).toBe("bc1qexample");
    expect(fetchMock).toHaveBeenCalledTimes(1);
    expect(fetchMock.mock.calls[0][1].headers.authorization).toBeUndefined();
    expect(JSON.parse(fetchMock.mock.calls[0][1].body)).toMatchObject({ jsonrpc: "2.0", method: "gettxout" });
  });

  it("retains Basic authentication compatibility for self-hosted Core gateways", async () => {
    vi.stubEnv("BITCOIN_RPC_URL", "https://rpc.example.test/");
    vi.stubEnv("BITCOIN_RPC_USER", "readonly");
    vi.stubEnv("BITCOIN_RPC_PASSWORD", "secret");
    const fetchMock = vi.fn().mockResolvedValueOnce({
      ok: true,
      json: async () => ({ result: null, error: null })
    });
    vi.stubGlobal("fetch", fetchMock);
    const response = responseMock();
    await handler({ method: "GET", query: { txid, vout: "0" } }, response);
    expect(response.statusCode).toBe(404);
    expect(fetchMock.mock.calls[0][1].headers.authorization).toMatch(/^Basic /);
    expect(JSON.parse(fetchMock.mock.calls[0][1].body).jsonrpc).toBe("1.0");
  });

  it("rejects a partial Basic credential pair", async () => {
    vi.stubEnv("BITCOIN_RPC_URL", "https://rpc.example.test/");
    vi.stubEnv("BITCOIN_RPC_USER", "readonly");
    const fetchMock = vi.fn();
    vi.stubGlobal("fetch", fetchMock);
    const response = responseMock();
    await handler({ method: "GET", query: { txid, vout: "0" } }, response);
    expect(response.statusCode).toBe(503);
    expect(response.body.code).toBe("rpc_misconfigured");
    expect(fetchMock).not.toHaveBeenCalled();
  });
});
