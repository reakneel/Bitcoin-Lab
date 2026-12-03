# Architecture
Bitcoin Lab is a browser-first React + TypeScript application built with Vite.
- `src/content`: six-stage roadmap.
- `src/experiments`: Merkle, bounded proof-of-work, UTXO, and P2P teaching models.
- `src/lib`: Web Crypto and byte helpers.
- `src/App.tsx`: interactive learning workspace.
- `src/__tests__`: unit tests.
No backend is required. Cryptographic operations use Web Crypto. Monetary values use integer satoshis. Learning progress is stored locally. No private keys are generated or persisted.
## Non-goals
No mainnet/testnet connection, full consensus client, wallet signing, transaction broadcast, real mining, or Lightning node integration.