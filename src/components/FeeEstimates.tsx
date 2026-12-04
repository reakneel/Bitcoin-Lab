import { useCallback, useEffect, useState } from "react";
import { Bar, BarChart, CartesianGrid, ResponsiveContainer, Tooltip, XAxis, YAxis } from "recharts";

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
      {estimates && (
        <div className="fee-chart">
          <div className="fee-chart-title"><strong>不同确认目标的费率对比</strong><span>实时 RPC · sat/vB</span></div>
          <div className="fee-chart-area">
            <ResponsiveContainer width="100%" height="100%">
              <BarChart data={estimates} margin={{ top: 10, right: 12, bottom: 0, left: 0 }}>
                <CartesianGrid strokeDasharray="3 3" stroke="#26364a" />
                <XAxis dataKey="targetBlocks" tickFormatter={(value) => value + " blocks"} stroke="#8293a8" tick={{ fontSize: 10 }} />
                <YAxis stroke="#8293a8" tick={{ fontSize: 10 }} />
                <Tooltip contentStyle={{ background: "#101b29", border: "1px solid #35465d", borderRadius: 8, color: "#e8edf5" }} formatter={(value: number) => [value == null ? "暂无估算" : value.toFixed(2) + " sat/vB", "费率"]} labelFormatter={(value) => "目标 " + value + " 个区块"} />
                <Bar dataKey="feeRateSatPerVbyte" fill="#d9a34c" radius={[5, 5, 0, 0]} />
              </BarChart>
            </ResponsiveContainer>
          </div>
        </div>
      )}
    </section>
  );
}
