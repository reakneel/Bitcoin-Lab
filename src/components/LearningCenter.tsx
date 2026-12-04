import { useEffect, useMemo, useState } from "react";
import { Bar, BarChart, CartesianGrid, ResponsiveContainer, Tooltip, XAxis, YAxis } from "recharts";
import { learningModules } from "../content/learning";

type Props = { stage: string; onSelectLab: (lab: "sha256" | "merkle" | "pow" | "network" | "utxo" | "economics" | "lightning") => void };

const powWork = [4, 8, 12, 16, 20, 24].map(bits => ({ bits: bits + " bits", expectedHashes: Math.pow(2, bits) }));

const subsidy = [
  { epoch: "2009", height: "0", reward: 50 },
  { epoch: "2012", height: "210k", reward: 25 },
  { epoch: "2016", height: "420k", reward: 12.5 },
  { epoch: "2020", height: "630k", reward: 6.25 },
  { epoch: "2024", height: "840k", reward: 3.125 },
  { epoch: "2028*", height: "1,050k", reward: 1.5625 },
  { epoch: "2032*", height: "1,260k", reward: 0.78125 }
];

const diagrams: Record<string, string[]> = {
  hash: ["任意输入", "SHA-256", "256 bit 摘要"],
  keys: ["随机私钥", "椭圆曲线乘法", "公钥", "脚本 / 地址"],
  signatures: ["交易摘要", "私钥签名", "签名 + 公钥", "节点验证"],
  transaction: ["引用旧 UTXO", "输入 + 解锁数据", "交易验证", "创建新输出"],
  utxo: ["创建输出", "进入 UTXO 集", "被交易引用", "从 UTXO 集移除"],
  scripts: ["锁定脚本", "输入提供 witness", "脚本执行", "允许 / 拒绝花费"],
  block: ["交易列表", "Merkle Tree", "Merkle Root", "80-byte 区块头"],
  pow: ["区块头字段", "双 SHA-256", "哈希 ≤ Target?", "有效 PoW"],
  difficulty: ["统计 2016 区块", "计算实际用时", "调整 Target", "下一周期"],
  peer: ["地址发现", "TCP 连接", "version / verack", "交换数据"],
  propagation: ["节点接收", "本地验证", "进入 mempool / 链", "转发给 peers"],
  reorg: ["两个有效分支", "累计工作量比较", "切换活动链", "旧分支断开"],
  issuance: ["50 BTC", "25 BTC", "12.5 BTC", "6.25 → 3.125 BTC"],
  fees: ["交易进入 mempool", "按费率竞争区块空间", "矿工选择交易", "区块确认"],
  mining: ["算力 + 设备", "耗电成本", "补贴 + 手续费", "运营盈亏"],
  channels: ["链上开通", "交换承诺状态", "链下多次支付", "链上关闭"],
  routing: ["发送方", "中间节点", "中间节点", "接收方"],
  tradeoffs: ["链上全局结算", "通道锁定资金", "链下更新状态", "最终链上结算"]
};

export default function LearningCenter({ stage, onSelectLab }: Props) {
  const module = learningModules.find(item => item.id === stage) ?? learningModules[0];
  const [topicId, setTopicId] = useState(module.topics[0].id);
  const [completed, setCompleted] = useState<string[]>(() => {
    try { return JSON.parse(localStorage.getItem("bitcoin-lab-lessons") || "[]"); } catch { return []; }
  });
  useEffect(() => { try { localStorage.setItem("bitcoin-lab-lessons", JSON.stringify(completed)); } catch {} }, [completed]);
  useEffect(() => setTopicId(module.topics[0].id), [stage]);
  const topic = useMemo(() => module.topics.find(item => item.id === topicId) ?? module.topics[0], [module, topicId]);
  const diagram = diagrams[topic.id] ?? [];

  return (
    <section className="learning-center panel">
      <div className="learning-kicker">GUIDED COURSE · KNOWLEDGE / DIAGRAM / PRACTICE</div>
      <div className="learning-head">
        <div>
          <h2>{module.number} / {module.title}</h2>
          <p>{module.intro}</p>
        </div>
        <div className="learning-progress"><span>{completed.length} / {learningModules.reduce((sum, item) => sum + item.topics.length, 0)} 节已完成</span><div><i style={{ width: `${completed.length / learningModules.reduce((sum, item) => sum + item.topics.length, 0) * 100}%` }} /></div><span className="learning-level">{module.subtitle}</span></div>
      </div>

      <div className="learning-layout">
        <nav className="topic-list" aria-label="本章知识点">
          {module.topics.map((item, index) => (
            <button key={item.id} className={topic.id === item.id ? "active" : ""} onClick={() => setTopicId(item.id)}>
              <span>{completed.includes(item.id) ? "✓" : String(index + 1).padStart(2, "0")}</span>{item.title}
            </button>
          ))}
        </nav>

        <article className="topic-content">
          <div className="topic-title-row">
            <div>
              <div className="eyebrow">LESSON {module.number}.{module.topics.findIndex(item => item.id === topic.id) + 1}</div>
              <h3>{topic.title}</h3>
            </div>
            <span className="topic-objective">学习目标：{topic.objective}</span>
          </div>
          <p className="topic-explanation">{topic.explanation}</p>

          <div className="topic-section">
            <h4>核心概念</h4>
            <ul className="concept-list">{topic.keyPoints.map(point => <li key={point}>{point}</li>)}</ul>
          </div>

          {topic.id === "issuance" ? (
            <div className="topic-chart">
              <div className="topic-chart-heading">
                <div><h4>区块补贴阶梯图</h4><p>每 210,000 个区块减半 · 协议规则</p></div>
                <span>BTC / block</span>
              </div>
              <div className="chart-wrap">
                <ResponsiveContainer width="100%" height="100%">
                  <BarChart data={subsidy} margin={{ top: 12, right: 12, bottom: 0, left: 0 }}>
                    <CartesianGrid strokeDasharray="3 3" stroke="#26364a" />
                    <XAxis dataKey="epoch" stroke="#8293a8" tick={{ fontSize: 11 }} />
                    <YAxis stroke="#8293a8" tick={{ fontSize: 11 }} />
                    <Tooltip contentStyle={{ background: "#101b29", border: "1px solid #35465d", borderRadius: 8, color: "#e8edf5" }} formatter={(value: number) => [value + " BTC", "区块补贴"]} />
                    <Bar dataKey="reward" fill="#d9a34c" radius={[5, 5, 0, 0]} />
                  </BarChart>
                </ResponsiveContainer>
              </div>
              <div className="chart-footnote">* 2028、2032 为按协议高度推算的预计减半阶段，并非对实际发生日期的保证。当前 3.125 BTC 补贴自 2024 年第 4 次减半起生效。</div>
            </div>
          ) : topic.id === "pow" ? (
            <div className="topic-chart">
              <div className="topic-chart-heading">
                <div><h4>PoW 搜索难度增长</h4><p>简化模型：目标每增加 1 bit 难度，期望尝试次数约翻倍</p></div>
                <span>期望哈希次数 · log scale</span>
              </div>
              <div className="chart-wrap">
                <ResponsiveContainer width="100%" height="100%">
                  <BarChart data={powWork} margin={{ top: 12, right: 12, bottom: 0, left: 0 }}>
                    <CartesianGrid strokeDasharray="3 3" stroke="#26364a" />
                    <XAxis dataKey="bits" stroke="#8293a8" tick={{ fontSize: 10 }} />
                    <YAxis scale="log" domain={[10, "auto"]} allowDataOverflow stroke="#8293a8" tick={{ fontSize: 10 }} />
                    <Tooltip contentStyle={{ background: "#101b29", border: "1px solid #35465d", borderRadius: 8, color: "#e8edf5" }} formatter={(value: number) => [value.toLocaleString() + " hashes", "期望尝试次数"]} />
                    <Bar dataKey="expectedHashes" fill="#d9a34c" radius={[5, 5, 0, 0]} />
                  </BarChart>
                </ResponsiveContainer>
              </div>
              <div className="chart-footnote">该图展示均匀随机哈希模型下的期望搜索工作量，不代表某个真实矿机的算力或实际出块时间。</div>
            </div>
          ) : (
            <div className="topic-diagram">
              <div className="diagram-heading"><h4>工作流程 / 结构图</h4><span>概念示意</span></div>
              <div className="diagram-flow">
                {diagram.map((step, index) => (
                  <div className="diagram-step-wrap" key={step}>
                    <div className="diagram-step"><small>STEP {index + 1}</small><strong>{step}</strong></div>
                    {index < diagram.length - 1 && <span className="diagram-arrow">→</span>}
                  </div>
                ))}
              </div>
            </div>
          )}

          <div className="topic-section guide-section">
            <h4>操作指南：跟着做一遍</h4>
            <ol className="operation-steps">{topic.steps.map(step => <li key={step}>{step}</li>)}</ol>
          </div>
          <div className="observation-box"><strong>完成后应该观察到</strong><p>{topic.observe}</p></div>
          <div className="lesson-actions">
            <button className="lesson-complete" onClick={() => { setCompleted(items => items.includes(topic.id) ? items.filter(id => id !== topic.id) : [...items, topic.id]); window.dispatchEvent(new Event("bitcoin-lab-progress")); }}>{completed.includes(topic.id) ? "✓ 已完成本节（撤销）" : "标记本节完成"}</button>
            <button className="lesson-lab" onClick={() => { onSelectLab(topic.lab as "sha256" | "merkle" | "pow" | "network" | "utxo" | "economics" | "lightning"); document.getElementById("lab-workbench")?.scrollIntoView({ behavior: "smooth", block: "start" }); }}>打开 {topic.lab.toUpperCase()} 实验 →</button>
          </div>
        </article>
      </div>
    </section>
  );
}
