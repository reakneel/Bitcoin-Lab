# Bitcoin Lab

An interactive, browser-first Bitcoin learning and simulation workspace built with React, TypeScript and Vite.

## Included labs
- SHA-256 explorer (Web Crypto)
- Double-SHA-256 Merkle tree builder
- Bounded proof-of-work nonce search
- Deterministic P2P propagation model
- Synthetic UTXO selection using integer satoshis
- Mining economics and Lightning topics in the learning roadmap

## Development
Node.js 20+ and npm 10+:

```bash
npm install
npm run dev
npm test
npm run build
```

## Safety and scope
Educational simulations only. The app does not connect to Bitcoin mainnet/testnet, manage private keys, sign or broadcast transactions, mine real blocks, or connect to Lightning nodes. See `docs/` for architecture, learning roadmap, experiment details, and known limitations.

## Project status
Core interactive labs and automated tests are in place. Advanced elliptic-curve signatures, full Bitcoin transaction serialization, realistic mesh P2P, difficulty retargeting, multi-hop Lightning, and full CI verification remain future work.
