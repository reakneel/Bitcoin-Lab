import { doubleSha256Hex, leadingZeroBits } from '../lib/crypto';
export type MiningResult = { nonce:number; hash:string; attempts:number; elapsedMs:number };
export async function mineToyBlock(payload:string,difficultyBits:number,maxAttempts=2_000_000,onProgress?:(attempts:number)=>void,shouldCancel?:()=>boolean):Promise<MiningResult|null>{
 if(!Number.isInteger(difficultyBits)||difficultyBits<0||difficultyBits>32)throw new RangeError('Difficulty must be between 0 and 32 bits');
 if(!Number.isSafeInteger(maxAttempts)||maxAttempts<1)throw new RangeError('maxAttempts must be a positive safe integer');
 const started=performance.now();const encoder=new TextEncoder();
 for(let nonce=0;nonce<maxAttempts;nonce++){if(shouldCancel?.())return null;const hash=await doubleSha256Hex(encoder.encode(`${payload}:${nonce}`));if(leadingZeroBits(hash)>=difficultyBits)return{nonce,hash,attempts:nonce+1,elapsedMs:performance.now()-started};if((nonce+1)%128===0){onProgress?.(nonce+1);await new Promise<void>(resolve=>setTimeout(resolve,0));}}
 onProgress?.(maxAttempts);return null;
}