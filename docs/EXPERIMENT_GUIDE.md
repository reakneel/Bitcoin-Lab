# Experiment Guide
All experiments are local educational simulations.
- **SHA-256:** edit UTF-8 input and observe the 32-byte digest.
- **Merkle:** text payloads are double-SHA256 hashed; adjacent 32-byte hashes are concatenated and double-hashed. Odd nodes are duplicated. Inputs are not serialized Bitcoin transactions.
- **PoW:** hashes UTF8(payload + ':' + nonce), checking leading zero bits. This is not an 80-byte Bitcoin block header or compact nBits target.
- **UTXO:** selects synthetic spendable outputs using integer satoshis, fee and change. No transaction is signed or broadcast.
- **P2P:** deterministic star-topology latency model, not a full Bitcoin mesh.
- **Mining economics:** energy and electricity calculator; no revenue forecast.
- **Lightning:** single-channel balance toy model; no HTLCs or routing graph.
Never enter real seed phrases or private keys.