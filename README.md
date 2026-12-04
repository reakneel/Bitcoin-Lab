# Bitcoin Lab

Bitcoin Lab is a protocol laboratory with a browser learning interface and a Rust integration layer. It deliberately delegates authoritative chainstate and consensus decisions to a current Bitcoin Core node instead of embedding a stale or partial consensus implementation.

## Protocol workspace

- **secp256k1:** compressed public-key derivation, DER ECDSA signing/verification, and BIP340 Schnorr signing/verification.
- **Block headers and difficulty research:** exact 80-byte header serialization, double-SHA-256 block hash, compact target conversion, proof-of-work comparison, and a network-parameterized next-work calculator covering retarget boundaries, fourfold timespan clamping, testnet minimum-difficulty exceptions, and regtest no-retargeting. It still does not validate full contextual header ancestry, median-time-past, or every network deployment rule.
- **Transactions:** canonical Bitcoin consensus serialization/deserialization and txid/wtxid access through rust-bitcoin.
- **Bitcoin Core RPC:** authenticated JSON-RPC 1.0 client supporting chain/network information, block and header retrieval, UTXO queries, mempool acceptance, raw transaction broadcast, block submission, and peer/mempool inspection.
- **Chain tracking:** reorg-aware active-chain observer that bootstraps a bounded recent-header window, emits connected/disconnected paths, and can persist/recover its validated header window through an atomic JSON-file replacement. This is a header index, not a UTXO database or independent chainstate.
- **Validation boundary:** transaction acceptance is delegated to Core against its active UTXO set and mempool policy; block submission delegates full contextual block validation to Core.
- **P2P primitives:** Bitcoin message envelope framing, async TCP transport, version/verack handshake with minimum-version, message-order, duplicate-message, and self-connection checks; the local version advertises transaction-relay support. Outbound peer broadcasting is supported. This is not a complete independent P2P node.
- **Lightning:** authenticated LND REST adapter for node info, fee-bounded route queries, and fee-bounded Router.SendPayment with per-payment timeout. Supports LND self-signed TLS via an explicit CA certificate. A three-node LND Regtest job verifies a real Alice → Bob → Carol multi-hop payment through this adapter. LND performs channel state, route selection, and HTLC forwarding.

## Development

Requirements: Node.js 22+, npm 10+, stable Rust toolchain, and (for live integration) Bitcoin Core 32.1 or compatible.

    npm install
    npm run dev
    npm test
    npm run build
    cargo test --workspace --all-targets

## Vercel deployment

The browser learning interface is deployed at https://bitcoin-lab-test2022satres-projects.vercel.app and is automatically rebuilt from `main`. Vercel serves the Vite/React frontend only. The Rust protocol crate, Bitcoin Core RPC service, and LND adapter are not hosted as Vercel functions; real-node integration is exercised separately by the Regtest CI jobs.

The deployed UI currently provides educational simulations. It does not connect the browser to a live Bitcoin node, sign transactions, or broadcast mainnet transactions. The `/api/health` endpoint reports the Vercel function runtime and deployed commit; its capability flags intentionally report live Bitcoin RPC and native Lightning as unavailable. Keep RPC credentials, macaroon values, and wallet secrets out of Vite client-side environment variables.

## Bitcoin Core RPC

Create a dedicated RPC user or pass the contents of Bitcoin Core's cookie file to the host process. Construct CoreRpcClient with the RPC endpoint and credentials, or use CoreRpcClient::from_cookie. Keep credentials server-side; never expose RPC passwords or cookie contents to browser code.

The Rust adapter uses Bitcoin Core JSON-RPC 1.0. It exposes testmempoolaccept for transactions and submitblock for blocks. Mempool acceptance includes consensus checks and local policy; it is not identical to block-context validation. Bitcoin Core remains the authority for active-chain selection, UTXO state, and contextual block rules.

## Regtest acceptance

The CI workflow downloads the pinned Bitcoin Core 32.1 Linux binary, verifies its published SHA256 checksum list, starts two isolated Regtest nodes, and runs scripts/regtest-mesh-smoke.sh. The script checks a real P2P connection, block synchronization, a competing branch, convergence after a reorganization, and transaction propagation between peers.

To run the same test locally, start two Bitcoin Core Regtest nodes with separate data directories and RPC ports, then set NODE1_CLI_ARGS and NODE2_CLI_ARGS as shown in the workflow.

## Lightning integration

Multi-hop Lightning payments require reachable LND nodes, funded channels, and valid invoices. Configure LND REST base URL and macaroon in the host application. Never expose macaroons or wallet secrets to browser code.

## Important scope boundary

This repository is **not an independent Bitcoin full node**. Bitcoin Core supplies the full node implementation and authoritative consensus engine. Bitcoin Lab currently provides protocol primitives, RPC integration, and limited P2P transport experiments. It does not independently implement a persistent UTXO database, block connect/disconnect and undo data, chain selection/reorganization, full headers/block synchronization, inbound peer lifecycle, peer discovery, compact-block relay, or all BIP message state machines.

The difficulty calculator models Bitcoin-style retarget boundaries, fourfold timespan clamping, testnet minimum-difficulty exceptions, and regtest no-retargeting. Full contextual header validation—including median-time-past, ancestry, checkpoints, and all network deployments—remains delegated to Bitcoin Core. Lightning remains an LND adapter; despite the live multi-hop acceptance test, this repository does not implement the native BOLT channel state machine, HTLC lifecycle, commitment transactions, or on-chain recovery.

Do not use this project to custody funds or broadcast mainnet transactions until it has undergone security review and end-to-end validation. Regtest success demonstrates integration behavior, not production readiness.


## Connect a real Bitcoin Core node to the Vercel dashboard

The web dashboard includes a read-only `/api/node-status` endpoint. To enable it, configure these **server-side** Vercel environment variables for the deployment:

- `BITCOIN_RPC_URL`: an HTTPS URL for a private Bitcoin Core RPC gateway.
- `BITCOIN_RPC_USER`: the dedicated RPC username.
- `BITCOIN_RPC_PASSWORD`: the dedicated RPC password.

Do not expose Bitcoin Core RPC directly to the public internet and do not put credentials in `VITE_*` variables. The endpoint only calls `getblockchaininfo`, `getnetworkinfo`, `getmempoolinfo`, and `getpeerinfo`; it has no arbitrary RPC method parameter and cannot submit transactions or control wallets. It requires HTTPS except for localhost development. Place an authenticated HTTPS gateway or private network connector in front of the node, restrict it to read-only methods, and use a dedicated low-privilege credential. After setting the variables, redeploy the Vercel project.

Until those variables are configured, the UI explicitly reports that the node is not configured rather than showing fabricated chain data.


## Read-only block and transaction explorer

- `GET /api/block?height=840000` resolves the active-chain block and returns a compact summary plus up to 20 transaction IDs.
- `GET /api/transaction?txid=<64-hex-txid>` returns transaction size, confirmation metadata, inputs, and outputs.

Both endpoints use the server-only Bitcoin Core RPC credentials. They accept no arbitrary RPC method or parameter list and never broadcast transactions. Block lookup is limited to the active chain. Historical transaction lookup requires Bitcoin Core's transaction index (`-txindex`); unconfirmed mempool transactions can also be queried. These endpoints remain unavailable until the private HTTPS RPC gateway is configured.


## Read-only UTXO lookup

`GET /api/utxo?txid=<64-hex-txid>&vout=0` checks one transaction output using Bitcoin Core's `gettxout` RPC (including the mempool). It returns the current unspent value in BTC and satoshis, confirmation count, script type/address, and the best-block hash. A spent or unknown output returns `404 utxo_spent_or_unknown`. This lookup reads the node's UTXO set and does **not** require `-txindex`; historical transaction lookup via `/api/transaction` still requires `-txindex` for confirmed transactions.
