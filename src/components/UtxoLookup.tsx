import { useState } from "react";

type UtxoResult = {
  status: "ok";
  txid: string;
  vout: number;
  bestBlock: string;
  confirmations: number;
  coinbase: boolean;
  valueBtc: number;
  valueSats: number;
  scriptPubKey: { hex: string; type: string; address: string | null; asm: string | null };
};

export default function UtxoLookup() {
  const [txid, setTxid] = useState("");
  const [vout, setVout] = useState("0");
  const [result, setResult] = useState<UtxoResult | null>(null);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);

  async function lookup() {
    setBusy(true);
    setError("");
    setResult(null);
    try {
      const params = new URLSearchParams({ txid: txid.trim(), vout: vout.trim() });
      const response = await fetch(`/api/utxo?${params.toString()}`, { cache: "no-store" });
      const data = await response.json();
      if (!response.ok) throw new Error(data.message || "UTXO 查询失败");
      setResult(data as UtxoResult);
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : "查询失败，请检查节点连接");
    } finally {
      setBusy(false);
    }
  }

  return <section className="panel utxo-lookup">
    <div className="eyebrow">BITCOIN CORE · UTXO SET</div>
    <div className="explorer-heading"><h2>UTXO 查询</h2><span>实时未花费输出</span></div>
    <div className="utxo-form">
      <label>TRANSACTION ID<input value={txid} onChange={event => setTxid(event.target.value)} placeholder="输入 64 位 TXID" spellCheck={false} autoComplete="off" /></label>
      <label>OUTPUT INDEX<input value={vout} onChange={event => setVout(event.target.value)} inputMode="numeric" placeholder="0" /></label>
      <button className="primary" disabled={busy || !txid.trim()} onClick={() => void lookup()}>{busy ? "查询中…" : "检查 UTXO"}</button>
    </div>
    {error && <p className="explorer-error" role="alert">{error}</p>}
    {result && <div className="explorer-result">
      <div className="explorer-stats">
        <div><small>价值</small><strong>{result.valueBtc.toFixed(8)} BTC</strong></div>
        <div><small>SATOSHI</small><strong>{result.valueSats.toLocaleString()}</strong></div>
        <div><small>确认数</small><strong>{result.confirmations.toLocaleString()}</strong></div>
        <div><small>脚本类型</small><strong>{result.scriptPubKey.type}</strong></div>
      </div>
      <p><small>OUTPOINT</small><code>{result.txid}:{result.vout}</code></p>
      {result.scriptPubKey.address && <p><small>ADDRESS</small><code>{result.scriptPubKey.address}</code></p>}
      <p><small>BEST BLOCK</small><code>{result.bestBlock}</code></p>
      <p className="explorer-muted">{result.coinbase ? "Coinbase 输出；需满足 100 个区块的成熟度要求才能花费。" : "该输出当前存在于节点 UTXO 集中。"} 查询包含内存池中的未花费输出。</p>
    </div>}
    {!result && !error && <p className="explorer-muted">通过 txid 和输出索引检查某个 outpoint 是否仍未花费。该查询直接读取 Bitcoin Core UTXO 集，不需要启用 -txindex。</p>}
  </section>;
}
