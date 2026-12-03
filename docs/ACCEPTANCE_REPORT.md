# Engineering Acceptance Report

Acceptance snapshot: 2026-12-03.

## Implemented and pushed to main

- Six-stage learning roadmap with local progress persistence.
- SHA-256 explorer using browser Web Crypto.
- Double-SHA-256 Merkle tree builder with odd-leaf duplication and inclusion-proof verification.
- Bounded PoW nonce search with difficulty controls, progress reporting, and cancellation hook in the engine.
- Synthetic UTXO selection using integer satoshis, fee, change, and insufficient-funds handling.
- Deterministic peer propagation simulator with configurable peer count.
- Mining energy/electricity calculator.
- Single-channel Lightning balance simulator.
- Responsive dark UI, mobile layout, keyboard focus styles, and reduced-motion support.
- Unit tests for cryptographic helpers, Merkle proofs, P2P ordering, and UTXO selection.
- GitHub Actions workflow for install, production build, and tests.

## CI verification

- Repository: `reakneel/Bitcoin-Lab`
- Branch: `main`
- Verified commit: `113d4b7974cd3d29d50532ea1571f54d6c1c643c`
- Workflow run: `47127085771`
- `npm install`: passed
- `npm run build`: passed
- `npm test`: passed

## Known educational limitations

- PoW hashes a toy payload and nonce, not a serialized 80-byte Bitcoin block header or compact nBits target.
- Merkle inputs are text payloads, not serialized Bitcoin transactions; txid display endianness is not modeled.
- P2P is a deterministic star-topology latency demonstration, not a full Bitcoin mesh protocol.
- UTXO and Lightning experiments use synthetic state and never sign or broadcast transactions.
- Full elliptic-curve signatures, complete transaction serialization, difficulty retargeting, realistic fork choice/reorganization, and multi-hop Lightning routing remain future work.

## Acceptance result

The current main-branch snapshot passes the configured GitHub Actions build and unit-test pipeline. This is an MVP acceptance, not a claim of protocol-complete Bitcoin implementation.
