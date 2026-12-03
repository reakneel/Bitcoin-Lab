export const roadmap = [
 {id:'crypto',number:'01',title:'密码学基础',subtitle:'Cryptography',description:'理解哈希、数字签名与公私钥体系。',lessons:['SHA-256 与雪崩效应','椭圆曲线与密钥对','ECDSA、Schnorr 与签名验证'],labs:['sha256','signature']},
 {id:'chain',number:'02',title:'区块链基础',subtitle:'Blockchain & UTXO',description:'从交易、UTXO、区块头到 Merkle Tree。',lessons:['交易与 UTXO 模型','区块头与哈希链接','Merkle Tree 与包含性证明'],labs:['merkle','utxo']},
 {id:'consensus',number:'03',title:'工作量证明',subtitle:'Proof of Work',description:'模拟矿工竞争、Nonce 搜索与难度目标。',lessons:['双重 SHA-256','Nonce 与 Target','难度调整与最长链规则'],labs:['pow','difficulty']},
 {id:'network',number:'04',title:'分布式网络',subtitle:'P2P & Consensus',description:'观察节点传播、网络延迟与链分叉。',lessons:['节点发现与交易传播','区块传播延迟','分叉与链重组'],labs:['network']},
 {id:'economics',number:'05',title:'挖矿经济学',subtitle:'Mining Economics',description:'分析算力、电价、设备效率与矿工收入。',lessons:['ASIC 与矿池','减半与区块补贴','手续费市场与安全预算'],labs:['economics']},
 {id:'scaling',number:'06',title:'扩容与未来',subtitle:'Scaling & Future',description:'探索 Lightning、侧链与后量子密码学。',lessons:['支付通道基础','Lightning 路由与流动性','量子计算与密码学迁移'],labs:['lightning']}
];