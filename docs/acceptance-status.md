# Bitcoin Lab acceptance status

Last implementation pass: December 2026

The Rust chain observer now supports an opt-in durable bounded header index (`ChainTracker::open`, `persist`, and `sync_persisted`). The store validates version, hash shape, and parent/height continuity on load, and writes through a synced temporary file followed by rename. A live Regtest test now persists, reopens, and resynchronizes this index. It remains an observer cache: Bitcoin Core still owns the authoritative UTXO set and chain selection. The RPC integration also constructs a wallet-funded PSBT, signs/finalizes it, checks positive mempool acceptance, and broadcasts the raw transaction through the Rust client.

## Completed in this pass

- Removed the deprecated libbitcoinconsensus feature dependency; current Bitcoin Core no longer provides libbitcoinconsensus as a supported full-node validation interface.
- Added an authenticated Bitcoin Core JSON-RPC 1.0 client with Basic authentication and cookie-based construction.
- Added RPC methods for chain/network information, block hash/block/header retrieval, UTXO queries, mempool acceptance, raw transaction broadcast, block submission, peer inspection/control, and Regtest block generation.
- Routed transaction acceptance and block submission through the connected Bitcoin Core node rather than claiming local partial script validation is full consensus.
- Added mock-server tests for authenticated RPC requests, null success results, and preservation of Core RPC errors.
- Added live wallet-backed Regtest coverage that constructs/funds/signs/finalizes a PSBT, verifies positive `testmempoolaccept`, broadcasts via the Rust `sendrawtransaction` method, and checks the resulting mempool entry.
- Hardened P2P version/verack handling with minimum protocol-version checks, self-connection nonce detection, duplicate-verack rejection, and a byte-layout test.
- Added a bounded, reorg-aware active-chain tracker with an opt-in durable JSON header index, atomic replacement, version/hash/ancestry validation, and reopen/resync support; unit tests cover reorg reconciliation, malformed stores, invalid branches, and history bounds.
- Added a two-node Regtest acceptance script that checks P2P connection, block synchronization, a competing branch, and chain convergence after reorganization.
- Added a CI job that installs a pinned Bitcoin Core 32.1 release, verifies the archive checksum, and runs the two-node Regtest acceptance workflow.

## Latest verified CI

- Workflow run: [CI #144](https://github.com/reakneel/Bitcoin-Lab/actions/runs/47163830183)
- Result: all three jobs succeeded.
- Rust workspace: 34 tests passed, 0 failed; two live-node integration tests are intentionally ignored in the ordinary unit-test job and run explicitly in their Regtest jobs.
- Web: production build succeeded; 7 tests passed across 4 test files.
- Bitcoin Core 32.1 Regtest: two nodes connected over P2P, synchronized blocks, built competing branches, and converged after reorganization at height 103.
- Live Rust RPC integration: 1 test passed against the running Regtest node, verifying chain info, block/header lookup, peer state, active chain tips, matured coinbase UTXO lookup, mempool inspection, rejection of a transaction with a nonexistent input, positive wallet-funded transaction acceptance, raw transaction broadcast, propagation into the second node's mempool over P2P, and durable chain-index reopen/resync.

Three-node Lightning integration: 1 ignored test passed against three real LND 0.21.8-beta nodes on Bitcoin Core 32.1 Regtest. It opened Alice-Bob and Bob-Carol channels, discovered a two-hop route, and used the Rust LND adapter to settle an invoice at Carol through Bob. The adapter supports both ordinary HTTPS trust roots and an explicit custom CA for LND's self-signed certificate.
- Restart acceptance: node 2 was stopped and restarted with the same data directory; its height and best-block hash survived restart, and it rejoined the P2P mesh with both nodes converged.

## Remaining implementation backlog

### Independent node / protocol completeness
- No independent persistent UTXO database, block connect/disconnect, undo data, or chainstate recovery. The new chain tracker persists only a bounded header observer cache backed by Bitcoin Core, not a persistent chainstate implementation.
- No independent complete block validator, subsidy/fee accounting, contextual lock-time validation, chain selection, or reorganization engine. These responsibilities are delegated to Bitcoin Core.
- Difficulty calculation now models mainnet-style retargets, testnet minimum-difficulty behavior, and regtest no-retargeting, but it is not a full contextual header validator and does not cover every deployment/network-specific consensus rule.
- P2P code is still a transport/handshake/outbound-broadcast layer; it does not implement complete headers synchronization, block download/validation, inbound peer lifecycle, peer discovery/address management, inventory relay, compact blocks, or all BIP message state machines. The real two-node test validates Bitcoin Core's P2P implementation, not a complete independent implementation in this crate.
- Lightning remains an LND REST/router adapter; native BOLT channel state, HTLC lifecycle, commitment transactions, and on-chain recovery are not implemented in this repository.

### Acceptance and hardening
- Add positive transaction relay/spend coverage across peers, stronger peer disconnect/reconnect assertions, and more than two competing branches.
- Add multi-process crash-recovery and corruption-injection acceptance for the Rust header-index store.
- Add fuzzing and differential tests against Bitcoin Core, including a corpus of contextual header sequences across mainnet, testnet, signet, and regtest.
- Add a three-node LND Regtest environment with funded channels and real multi-hop payment, failure, timeout, and recovery tests.
- Add secret handling, RPC TLS/allowlist guidance, rate limiting, and production threat modeling before exposing any RPC integration beyond localhost.

## Scope statement

Bitcoin Lab is not yet an independent Bitcoin full node or a native Lightning implementation. The verified result proves that the current adapter, chain tracker, web app, and Bitcoin Core two-node Regtest harness build and pass their present tests. It does not prove full independent protocol implementation or production readiness.
