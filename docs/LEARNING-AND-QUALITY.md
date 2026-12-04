# Bitcoin Lab learning and quality notes

## Learning workflow
1. Choose a curriculum module and read each lesson.
2. Follow the lesson guide, then open its linked sandbox.
3. Distinguish conceptual simulations from live RPC observations.
4. Mark lessons complete, take the module quiz, and review explanations.
5. Export a local JSON learning report when needed.

## Data integrity
- Live node and fee panels must show server-side Bitcoin RPC responses.
- Failed RPC requests must never be replaced by hard-coded mainnet-looking values.
- Simulations are conceptual models, not mainnet measurements.
- Keep all RPC credentials server-side; never expose them through VITE-prefixed variables.

## Scope
Bitcoin Lab is an educational interface and protocol/RPC integration project, not an independent Bitcoin full node, wallet, or custody system. Bitcoin Core remains authoritative for consensus and chainstate.
