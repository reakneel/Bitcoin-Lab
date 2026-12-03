# Engineering Acceptance Report
Snapshot: 2026-12-03.
## Implemented
- Six-stage roadmap and responsive browser-first workspace.
- SHA-256 explorer and double-SHA256 Merkle builder with inclusion proofs.
- Bounded PoW nonce search with difficulty validation and cancellation hook.
- Synthetic UTXO selection using integer satoshis, fee, change and insufficient-funds validation.
- Deterministic peer propagation ordering.
- Mining energy/electricity calculator and single-channel Lightning simulation.
- Local progress persistence and accessible focus styles.
## Verification status
Core domain functions were syntax/type checked and smoke-tested locally. Full Vite production build and Vitest were not confirmed because dependency installation timed out in the authoring environment. GitHub Actions is configured to run build and tests after push.
## Limitations
PoW is not a serialized Bitcoin header; Merkle inputs are text rather than serialized transactions; P2P is a star topology; UTXO and Lightning use synthetic state. Full signatures, transaction serialization, difficulty retargeting, chain reorganization and multi-hop Lightning are future work.