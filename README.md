# Bitcoin Lab

Bitcoin Lab is evolving from a browser-first teaching MVP into a protocol laboratory. The web app remains the learning interface; protocol-sensitive work lives in a Rust workspace and uses Bitcoin ecosystem libraries where appropriate.

## Current protocol workspace

- **secp256k1:** compressed public-key derivation, DER ECDSA signing/verification, and BIP340 Schnorr signing/verification.
- **Block headers:** exact 80-byte field serialization, deserialization, double-SHA-256 block hash, compact target conversion, proof-of-work comparison, and a height-gated retarget helper with fourfold time clamps and powLimit. Network-specific difficulty exceptions and full contextual validation remain outstanding.
- **Transactions:** canonical Bitcoin consensus serialization/deserialization and txid/wtxid access through rust-bitcoin.
- **Script verification adapter:** prevout-backed transaction input script verification through rust-bitcoin's optional Bitcoin Core libconsensus binding. The caller must supply validated UTXOs and activation-appropriate flags.
- **P2P transport:** Bitcoin message envelope framing (magic, command, payload length, checksum), async TCP transport, version/verack handshake, and outbound peer mesh broadcasting.
- **Lightning:** authenticated LND REST adapter for node info, route queries, and Router.SendPayment. LND performs real route selection and HTLC forwarding.

## Development

Requirements: Node.js 22+, npm 10+, and stable Rust toolchain.

```bash
npm install
npm run dev
npm test
npm run build
cargo test --workspace --all-targets
```

## Regtest and Lightning integration

The repository includes a Bitcoin Core regtest smoke script at scripts/regtest-smoke.sh. It requires a running Bitcoin Core regtest daemon and bitcoin-cli. Multi-hop Lightning payments require reachable LND nodes, funded channels, and valid invoices. Configure LND REST base URL and macaroon in the host application. Never expose macaroons or wallet secrets to browser code.

## Important scope boundary

This repository is **not yet a complete independent Bitcoin full node**. The script-verification adapter checks input scripts against caller-supplied prevouts; it does not provide chainstate, block-level validation, UTXO lifecycle, coinbase maturity, fee/weight checks, contextual lock-time rules, or fork choice. The libconsensus binding is a script-verification component, not a substitute for a current Bitcoin Core node or complete consensus engine.

The current Rust code also does not implement a complete headers/block download and validation pipeline, reorg handling, compact-block relay, peer discovery/address management, inbound peer lifecycle, or all network-specific difficulty exceptions. The P2P layer currently covers framing, handshake, outbound peer sessions, and broadcast—not every BIP message/state machine. Lightning uses LND's router; it does not implement the BOLT channel state machine itself.

Do not use this project to custody funds or broadcast mainnet transactions. Protocol integration and test coverage must pass against Bitcoin Core and LND regtest before being considered release-ready.
