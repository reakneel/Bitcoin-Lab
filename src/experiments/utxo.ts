export type Outpoint = { txid:string; vout:number };
export type Utxo = Outpoint & { address:string; valueSats:number };
export type Payment = { from:string; to:string; amountSats:number; feeSats:number };
export type TransactionPreview = { inputs:Utxo[]; outputs:{address:string;valueSats:number}[]; feeSats:number; changeSats:number };
export function selectUtxos(utxos:Utxo[],payment:Payment):TransactionPreview {
 if(!Number.isSafeInteger(payment.amountSats)||payment.amountSats<=0)throw new RangeError('Payment amount must be positive whole satoshis');
 if(!Number.isSafeInteger(payment.feeSats)||payment.feeSats<0)throw new RangeError('Fee must be non-negative whole satoshis');
 const available=utxos.filter(coin=>coin.address===payment.from&&Number.isSafeInteger(coin.valueSats)&&coin.valueSats>0);
 const inputs:Utxo[]=[];let total=0;
 for(const coin of available){inputs.push(coin);total+=coin.valueSats;if(total>=payment.amountSats+payment.feeSats)break;}
 if(total<payment.amountSats+payment.feeSats)throw new Error('Insufficient funds');
 const changeSats=total-payment.amountSats-payment.feeSats;
 const outputs=[{address:payment.to,valueSats:payment.amountSats}];
 if(changeSats>0)outputs.push({address:payment.from,valueSats:changeSats});
 return{inputs,outputs,feeSats:payment.feeSats,changeSats};
}