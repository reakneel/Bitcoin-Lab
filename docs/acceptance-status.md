# Bitcoin Lab acceptance status

Last implementation pass: December 2026

## Completed in this pass

- Enabled rust-bitcoin's optional Bitcoin Core libconsensus binding in the workspace.
- Added a public transaction-input script verification adapter that resolves spent outputs through a caller-supplied prevout callback.
- Added tests for missing-prevout rejection and a successful OP_TRUE script spend.
- Added a height-gated difficulty retarget helper: non-boundary heights preserve the previous compact target; boundary heights use the existing fourfold clamp and powLimit cap.
- Added tests for the retarget interval boundary and invalid interval parameters.
- Updated the README to describe the new interfaces and keep the remaining protocol limitations explicit.

## Not complete / optimization backlog

- No persistent UTXO set or chainstate; no connect/disconnect, undo data, or reorganization handling.
- No full block validator: merkle-root validation, transaction/block structural rules, coinbase maturity, subsidy/fee accounting, sigop/weight limits, BIP30, BIP68 contextual checks, and chain selection remain unimplemented as an integrated pipeline.
- No network-parameterized difficulty engine for mainnet, testnet3/testnet4, signet, and regtest. In particular, testnet minimum-difficulty exceptions and complete contextual header rules remain outstanding.
- The libconsensus adapter is only a script verifier. The caller still owns prevout correctness, activation flags, and all non-script validation. It is not a full current Bitcoin Core consensus engine.
- P2P remains a transport/handshake/outbound-broadcast layer; headers synchronization, block download/validation, inbound peer lifecycle, peer discovery, inventory relay, compact blocks, and reorg synchronization are not complete.
- Lightning remains an LND REST/router adapter; native BOLT channel state, HTLC lifecycle, commitment transactions, and on-chain recovery are not implemented by this repository.

## Verification status

- Unit tests were added for the new behavior.
- GitHub source commits were pushed to main.
- No GitHub Actions run or commit status was returned for the latest implementation commits during this pass. Therefore the latest code is **not marked CI-verified** here.
- The regtest smoke script exists, but no live Bitcoin Core regtest session was run during this pass.
