import { afterEach, describe, expect, it, vi } from "vitest";
import handler from "../api/fee-estimates.js";

function responseMock() {
  return {
    headers: new Map(),
    statusCode: 200,
    body: undefined,
    setHeader(name, value) { this.headers.set(name, value); },
    status(code) { this.statusCode = code; return this; },
    json(body) { this.body = body; return this; }
  };
}

describe("GET /api/fee-estimates", () => {
  afterEach(() => {
    vi.unstubAllEnvs();
    vi.unstubAllGlobals();
  });

  it("returns sat/vB estimates for fixed confirmation targets", async () => {
    vi.stubEnv("BITCOIN_RPC_URL", "https://wild-compatible-rain.btc.quiknode.pro/test-token/");
    const fetchMock = vi.fn(async (_url, options) => {
      const request = JSON.parse(options.body);
      const target = request.params[0];
      return {
        ok: true,
        json: async () => ({ result: { feerate: target / 100000, errors: [] }, error: null })
      };
    });
    vi.stubGlobal("fetch", fetchMock);
    const response = responseMock();

    await handler({ method: "GET" }, response);

    expect(response.statusCode).toBe(200);
    expect(response.body.source).toBe("bitcoin_rpc_estimatesmartfee");
    expect(response.body.unit).toBe("sat/vB");
    expect(response.body.estimates.map(item => item.targetBlocks)).toEqual([2, 6, 12]);
    expect(response.body.estimates.map(item => item.feeRateSatPerVbyte)).toEqual([2, 6, 12]);
    expect(fetchMock).toHaveBeenCalledTimes(3);
    expect(JSON.parse(fetchMock.mock.calls[0][1].body).jsonrpc).toBe("2.0");
  });

  it("represents unavailable estimates as null rather than inventing a fee rate", async () => {
    vi.stubEnv("BITCOIN_RPC_URL", "https://rpc.example.test/");
    vi.stubGlobal("fetch", vi.fn().mockResolvedValue({
      ok: true,
      json: async () => ({ result: { errors: ["Insufficient data"], blocks: 6 }, error: null })
    }));
    const response = responseMock();

    await handler({ method: "GET" }, response);

    expect(response.statusCode).toBe(200);
    expect(response.body.estimates.every(item => item.feeRateSatPerVbyte === null)).toBe(true);
    expect(response.body.estimates[1].errors).toEqual(["Insufficient data"]);
  });

  it("rejects non-GET requests", async () => {
    const fetchMock = vi.fn();
    vi.stubGlobal("fetch", fetchMock);
    const response = responseMock();

    await handler({ method: "POST" }, response);

    expect(response.statusCode).toBe(405);
    expect(response.headers.get("Allow")).toBe("GET");
    expect(fetchMock).not.toHaveBeenCalled();
  });
});
