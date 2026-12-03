# Protocol acceptance gates

This document separates implemented primitives from full-node and Lightning acceptance. A green compilation job is necessary, never sufficient, for protocol completeness.

## Implemented in this milestone

| Area | Implementation | Automated evidence |
|---|---|---|
| ECDSA | secp256k1 signing, DER encoding, verification | round-trip and tamper rejection |
| Schnorr | BIP340 signature creation and verification | round-trip and tamper rejection |
| Header | 80-byte serialization, parse, double-SHA-256 | length and round-trip tests |
| Target | compact nBits decode/encode, sign/overflow checks | compact target and invalid-target tests |
| Retarget arithmetic | 4x elapsed-time clamp and powLimit cap | boundary tests |
| Transactions | consensus decode/encode, txid and wtxid | Bitcoin genesis coinbase vector |
| P2P | message framing, checksum, async TCP version/verack, outbound broadcast | wire tests and local TCP handshake |
| Lightning | authenticated LND REST adapter, route query, Router.SendPayment | requires live LND integration environment |

## Still required before claiming full Bitcoin protocol support

- Context-aware consensus validation: network parameters, MTP, future-time limits, difficulty exceptions, version rules, subsidy/halving, sigops, witness commitments, script flags, and complete script interpreter.
- Chainstate: UTXO persistence, block connection/disconnection, reorg safety, assume-valid/headers-first policy, pruning and crash recovery.
- P2P: inbound/outbound peer lifecycle, version negotiation, addrman, inventory/getdata, headers/block sync, compact blocks, transaction relay, bans, timeouts, backpressure and adversarial peer tests.
- Lightning: BOLT-compliant node state machine, channel funding and close lifecycle, commitment transactions, HTLC forwarding, onion packet handling, recovery, and multi-hop regtest payments across at least three independently running nodes.
- Interoperability: run a multi-node Bitcoin Core regtest network; compare headers, transactions, txids, block hashes, chain tips and invalid-block rejection against Bitcoin Core; run LND route/payment tests with funded channels.

## Release gate

A release may be labelled **protocol-integrated** only when the above live integration suite passes. It may be labelled **independent full node** only after the chainstate, script, consensus and P2P requirements are implemented and cross-checked against Bitcoin Core. This milestone must not be described as either.
