import { useCallback, useEffect, useState } from "react";

type NodeStatusData = {
  status: "connected";
  chain: string;
  blocks: number;
  headers: number;
  bestBlockHash: string;
  verificationProgress: number;
  difficulty: number;
  connections: number;
  version: string;
  mempoolTransactions: number;
  mempoolBytes: number;
  peers: number;
  sampledAt: string;
};

type NodeStatusResponse = {
  status: string;
  code?: string;
  message?: string;
} & Partial<NodeStatusData>;

export default function NodeStatus() {
  const [data, setData] = useState<NodeStatusData | null>(null);
  const [message, setMessage] = useState("正在检查节点连接…");
  const [loading, setLoading] = useState(false);

  const refresh = useCallback(async () => {
    setLoading(true);
    try {
      const response = await fetch("/api/node-status", { cache: "no-store" });
      const result = await response.json() as NodeStatusResponse;
      if (!response.ok || result.status !== "connected") {
        setData(null);
        setMessage(result.message || "节点暂不可用");
        return;
      }
      setData(result as NodeStatusData);
      setMessage("已连接 Bitcoin Core");
    } catch {
      setData(null);
      setMessage("无法访问节点状态接口");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void refresh();
    const interval = window.setInterval(() => void refresh(), 30000);
    return () => window.clearInterval(interval);
  }, [refresh]);

  return (
    <section className="node-status panel" aria-live="polite">
      <div className="node-status-heading">
        <div>
          <div className="eyebrow">LIVE NODE · READ-ONLY RPC</div>
          <h2>真实节点状态</h2>
        </div>
        <button className="node-refresh" onClick={() => void refresh()} disabled={loading}>
          {loading ? "检查中…" : "刷新状态"}
        </button>
      </div>
      <div className={`node-status-state ${data ? "online" : "offline"}`}>
        <span className="status-dot" />
        {message}
        {data && <span className="node-chain">{data.chain.toUpperCase()}</span>}
      </div>
      {data ? (
        <>
          <div className="node-metrics">
            <div><small>区块高度</small><strong>{data.blocks.toLocaleString()}</strong></div>
            <div><small>网络连接</small><strong>{data.connections}</strong></div>
            <div><small>内存池交易</small><strong>{data.mempoolTransactions.toLocaleString()}</strong></div>
            <div><small>验证进度</small><strong>{(data.verificationProgress * 100).toFixed(2)}%</strong></div>
          </div>
          <div className="node-hash">BEST BLOCK · {data.bestBlockHash}</div>
          <div className="node-meta">Bitcoin Core {data.version} · {data.peers} peers · 最近更新 {new Date(data.sampledAt).toLocaleTimeString()}</div>
        </>
      ) : (
        <p className="node-status-help">
          当前网页已部署，但尚未配置外部 Bitcoin Core RPC 网关。配置 Vercel 服务端环境变量后，这里会显示真实链高度、Peer 和 Mempool 数据。RPC 凭据只在服务端读取，不会发送到浏览器。
        </p>
      )}
    </section>
  );
}
