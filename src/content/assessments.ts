export type Question={id:string;prompt:string;choices:string[];answer:number;explanation:string};
const raw:Record<string,[string,string[],number,string][]>={
crypto:[["SHA-256 输出长度？",["128 bit","256 bit","512 bit","可变"],1,"SHA-256 固定输出 256 bit。"],["数字签名证明什么？",["交易已确认","拥有授权密钥","金额不变","节点已同步"],1,"签名证明满足花费授权条件，不代表交易确认。"]],
chain:[["UTXO 被花费后？",["原输出保留","旧输出消费并可能创建找零","自动转账户","改变高度"],1,"输入消费整个旧输出，找零是新输出。"],["手续费如何计算？",["输出减输入","输入减输出","固定 1 sat","地址长度决定"],1,"手续费等于输入总额减输出总额。"]],
consensus:[["有效 PoW 哈希条件？",["必须以 0000 开头","数值 ≤ target","nonce 等于高度","含 100 笔交易"],1,"共识比较哈希整数与 target。"],["活动链选择依据？",["区块数量","交易数量","累计工作量","时间戳"],2,"选择有效分支中累计工作量最大的链。"]],
network:[["收到 peer 区块后？",["直接信任","本地验证","询问矿工","只看时间戳"],1,"全节点独立验证收到的数据。"],["version/verack 用于？",["基础握手","签署交易","调整难度","建立通道"],0,"这两个消息完成基础 P2P 握手。"]],
economics:[["补贴减半周期？",["每年","210,000 区块","每次难度调整","矿工投票"],1,"区块补贴每 210,000 个区块减半。"],["矿工选择 mempool 交易考虑？",["费率和区块空间","姓名","备注长度","钱包品牌"],0,"矿工通常按费率等策略选择有限区块空间。"]],
scaling:[["Lightning 通道资金如何进入？",["无需链上交易","链上 funding 交易","中心服务器创建","修改高度"],1,"通道通常由链上资金交易锁定资金。"],["HTLC 主要作用？",["挖矿","带条件多跳支付","替代签名","增加容量"],1,"HTLC 用哈希条件和时间锁约束多跳支付完成或回退。"]]};
export const assessments:Record<string,Question[]>=Object.fromEntries(Object.entries(raw).map(([m,items])=>[m,items.map((q,i)=>({id:m+"-"+i,prompt:q[0],choices:q[1],answer:q[2],explanation:q[3]}))]));
