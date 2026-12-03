export type Peer = { id: number; latencyMs: number; online: boolean };
export type PropagationEvent = { peerId: number; receivedAtMs: number; hop: number };
/** Deterministic star-topology teaching model; not a real Bitcoin network. */
export function simulatePropagation(peers: Peer[], originId=0): PropagationEvent[] {
 const origin=peers.find(peer=>peer.id===originId); if(!origin||!origin.online) throw new Error('Origin peer must exist and be online');
 return peers.filter(peer=>peer.id!==originId&&peer.online).map(peer=>({peerId:peer.id,receivedAtMs:Math.max(0,peer.latencyMs),hop:1})).sort((a,b)=>a.receivedAtMs-b.receivedAtMs||a.peerId-b.peerId);
}