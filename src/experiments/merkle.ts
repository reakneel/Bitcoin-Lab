import { bytesToHex, concatBytes, doubleSha256Bytes, hexToBytes } from '../lib/crypto';
export type MerkleLevel = string[];
export type MerkleProofStep = { hash: string; position: 'left' | 'right' };
export async function buildMerkleTree(transactions: string[]): Promise<MerkleLevel[]> {
 if (!transactions.length) return [];
 let level = await Promise.all(transactions.map(async tx => bytesToHex(await doubleSha256Bytes(new TextEncoder().encode(tx)))));
 const levels: MerkleLevel[] = [level];
 while (level.length > 1) { const next: string[] = []; for (let i=0;i<level.length;i+=2) { const left=hexToBytes(level[i]); const right=hexToBytes(level[i+1] ?? level[i]); next.push(bytesToHex(await doubleSha256Bytes(concatBytes(left,right)))); } levels.push(next); level=next; }
 return levels;
}
export async function createMerkleProof(transactions: string[], leafIndex: number): Promise<MerkleProofStep[]> {
 if (!Number.isInteger(leafIndex)||leafIndex<0||leafIndex>=transactions.length) throw new RangeError('Leaf index is outside the transaction list');
 const levels=await buildMerkleTree(transactions); const proof:MerkleProofStep[]=[]; let index=leafIndex;
 for(let level=0;level<levels.length-1;level++){const row=levels[level];const siblingIndex=index%2===0?Math.min(index+1,row.length-1):index-1;proof.push({hash:row[siblingIndex],position:index%2===0?'right':'left'});index=Math.floor(index/2);}
 return proof;
}
export async function verifyMerkleProof(transaction:string,proof:MerkleProofStep[],expectedRoot:string):Promise<boolean>{
 let hash=await doubleSha256Bytes(new TextEncoder().encode(transaction));
 for(const step of proof){const sibling=hexToBytes(step.hash);hash=await doubleSha256Bytes(step.position==='left'?concatBytes(sibling,hash):concatBytes(hash,sibling));}
 return bytesToHex(hash).toLowerCase()===expectedRoot.toLowerCase();
}