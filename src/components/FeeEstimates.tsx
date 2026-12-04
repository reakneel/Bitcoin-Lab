import { useCallback, useEffect, useState } from "react";

type FeeEstimate = {
  targetBlocks: number;
  feeRateBtcPerKvB: number | null;
  feeRateSatPerVbyte: number | null;
  errors: string[];
};

type FeeResponse = {
  status: string;
  unit?: string;
  estimates?: FeeEstimate[];
  message?: string;
};

export default function FeeEstimates() {
  const [estimates, setEstimates] = useState<FeeEstimate[] | null>(null);
  const [message, setMessage] = useState("正在读取节点手续费估算…");
  const [loading, setLoading] = useState(false);

  const refresh = useCallback(async () => {
    setLoading(true);
    try {
      const response = await fetch("/api/fee-estimates", { cache: "no-store" });
      const result = await response.json() as FeeResponse;
      if (!response.ok || result.status !== "ok" || !Array.isArray(result.estimates)) {
        setEstimates(null);
        setMessage(result.message || "当前节点无法提供手续费估算");
        return;
      }
      setEstimates(result.estimates);
      setMessage("来自 Bitcoin RPC · estimatesmartfee");
    } catch {
      setEstimates(null);
      setMessage("手续费估算接口暂不可用");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void refresh();
    const interval = window.setInterval(() => void refresh(), 60000);
    return () => window.clearInterval(interval);
  }, [refresh]);

  return (
    <section className="fee-estimates panel" aria-live="polite">
      <div className="fee-heading">
        <div>
          <div className="eyebrow">NETWORK FEES · LIVE RPC</div>
          <h2>实时手续费估算</h2>
        </div>
        <button className="node-refresh" onClick={() => void refresh()} disabled={loading}>
          {loading ? "更新中…" : "刷新"}
        </button>
      </div>
      <p className="fee-source">{message}</p>
      {estimates ? (
        <div className="fee-grid">
          {estimates.map(item => (
            <div className="fee-card" key={item.targetBlocks}>
              <small>目标 {item.targetBlocks} 区块</small>
              <strong>{item.feeRateSatPerVbyte === null ? "暂无估算" : item.feeRateSatPerVbyte.toFixed(2)}</strong>
              <span>{item.feeRateSatPerVbyte === null ? "sat/vB unavailable" : "sat/vB"}</span>
              {item.errors.length > 0 && <em>{item.errors.join(" · ")}</em>}
            </div>
          ))}
        </div>
      ) : (
        <p className="fee-empty">未获得可用估算时不会填入猜测值。请确认 RPC 服务支持 estimatesmartfee。</p>
      )}
    </section>
  );
}
