# Bitcoin Lab staged delivery plan

This plan defines the acceptance gates for completing Bitcoin Lab. Each stage is delivered as one or more focused commits on `main`; a stage is not marked complete until its code and acceptance tests pass.

## Delivery rules

- Keep commits small and independently reviewable; use conventional commit messages.
- Every protocol feature must have deterministic unit tests and, where it interacts with Bitcoin Core or LND, a live Regtest integration test.
- Never describe a Bitcoin Core RPC adapter as an independent consensus or full-node implementation.
- Never mark a stage complete from documentation or mocked tests alone.
- Preserve the web application and existing verified CI while expanding protocol coverage.

## Stages and acceptance gates

| Stage | Scope | Acceptance gate |
|---|---|---|
| 0. Baseline | Existing Rust primitives, web app, Core RPC, chain observer | Existing CI #76 baseline remains green |
| 1. Regtest reliability | Restart persistence, peer reconnect, transaction/mempool rejection and relay checks | Two-node Core Regtest survives daemon restart and re-converges; Rust RPC checks real mempool/UTXO state |
| 2. Durable chain index | Persistent header index, atomic tip updates, startup recovery, reorg journal | Restart/recovery tests and reorg replay tests pass against a temporary database |
| 3. Transaction/UTXO layer | Explicit UTXO data model, spend/undo records, transaction indexing and consistency checks | Regtest-generated blocks and spends reconcile with Core; crash/replay tests pass |
| 4. Contextual consensus | Network parameters, header context/difficulty rules, subsidy/fee accounting, script verification boundary | Differential vectors against Bitcoin Core across mainnet/testnet/signet/regtest; no claim of full consensus until complete |
| 5. P2P protocol | Message codecs, handshake negotiation, peer lifecycle, addr/inv/getdata/headers/block flows, timeouts and bans | Rust implementation interoperates with Bitcoin Core peers on Regtest; multi-peer sync/reorg tests pass |
| 6. Independent node loop | Header sync, block download, validation pipeline, chainwork selection, connect/disconnect and recovery | A Rust-managed node independently syncs and follows a Core Regtest network without Core RPC supplying its chainstate |
| 7. Lightning test network | Three LND nodes, wallets, channels, invoices, route and payment lifecycle | Real multi-hop payment success plus failure/timeout/recovery cases on a disposable Regtest network |
| 8. Security and release | Secret handling, RPC access controls, fuzzing, differential testing, operational docs | Security checklist, fuzz corpus, reproducible CI and release acceptance report |

## Current truth

Stages 0's current baseline is verified by CI #76. Stage 1 onward remains in progress until the gates above are met. The current application is not an independent Bitcoin full node, and its Lightning functionality is an LND REST adapter rather than a native BOLT implementation.

## Commit discipline

Use one commit per coherent change, for example:

- `test(regtest): verify daemon restart persistence`
- `feat(chain): persist active header index`
- `feat(utxo): add reversible coin state transitions`
- `feat(consensus): validate contextual header rules`
- `feat(p2p): implement headers synchronization`
- `feat(node): add independent chain synchronization loop`
- `test(lightning): exercise three-node regtest payments`
- `chore(security): add fuzz and release gates`

A commit may introduce an incomplete stage only when its code is explicitly marked experimental and does not weaken the existing acceptance gate.