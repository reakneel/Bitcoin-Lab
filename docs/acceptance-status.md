# Bitcoin Lab acceptance status

Last implementation pass: December 2026

## Completed in this pass

- Removed the deprecated libbitcoinconsensus feature dependency; current Bitcoin Core no longer provides libbitcoinconsensus as a supported full-node validation interface.
- Added an authenticated Bitcoin Core JSON-RPC 1.0 client with Basic authentication and cookie-based construction.
- Added RPC methods for chain/network information, block hash/block/header retrieval, UTXO queries, mempool acceptance, raw transaction broadcast, block submission, peer inspection/control, and Regtest block generation.
- Routed transaction acceptance and block submission through the connected Bitcoin Core node rather than claiming local partial script validation is full consensus.
- Added mock-server tests for authenticated RPC requests, null success results, and preservation of Core RPC errors.
- Added a bounded, reorg-aware active-chain tracker that bootstraps recent header ancestry and emits disconnected/connected paths; unit tests cover reorg reconciliation, invalid branches, and history bounds.
- Added a two-node Regtest acceptance script that checks P2P connection, block synchronization, a competing branch, and chain convergence after reorganization.
- Added a CI job that installs a pinned Bitcoin Core release and runs the two-node Regtest acceptance workflow.
- Retained the existing protocol primitives and explicitly scoped their limitations.

## Remaining implementation backlog

### Independent node / protocol completeness
- No independent persistent UTXO database, block connect/disconnect, undo data, or chainstate recovery. The new chain tracker is an in-memory observer backed by Bitcoin Core, not a persistent chainstate implementation.
- No independent complete block validator, subsidy/fee accounting, contextual lock-time validation, chain selection, or reorganization engine. These responsibilities are delegated to Bitcoin Core.
- The standalone difficulty helper is not a complete network-parameterized difficulty engine; testnet minimum-difficulty rules and all network-specific exceptions are not implemented locally.
- P2P code is still a transport/handshake/outbound-broadcast layer; it does not implement complete headers synchronization, block download/validation, inbound peer lifecycle, peer discovery/address management, inventory relay, compact blocks, or all BIP message state machines.
- Lightning remains an LND REST/router adapter; native BOLT channel state, HTLC lifecycle, commitment transactions, and on-chain recovery are not implemented in this repository.

### Acceptance and hardening
- Confirm the latest GitHub Actions run is green; do not infer success from commit creation.
- Extend Regtest tests to invalid transaction rejection, mempool relay, restart persistence, peer disconnect/reconnect, and more than two competing branches.
- Add fuzzing and differential tests against Bitcoin Core.
- Add a three-node LND Regtest environment with funded channels and real multi-hop payment, failure, timeout, and recovery tests.
- Add secret handling, RPC TLS/allowlist guidance, rate limiting, and production threat modeling before exposing any RPC integration beyond localhost.

## Verification status

- Source changes have been pushed to main.
- The two-node Regtest workflow is now configured, but its result must be read from GitHub Actions before calling it passed.
- A CI pass is not a substitute for production security review or full independent-node implementation.
