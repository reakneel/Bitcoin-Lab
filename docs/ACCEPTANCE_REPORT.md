# Engineering Acceptance Report

Snapshot: 2026-12-03.

## Web MVP
The existing React/Vite learning UI and its JavaScript unit tests remain in place.

## Rust protocol milestone
Added a Rust workspace with:
- secp256k1 DER ECDSA and BIP340 Schnorr primitives;
- 80-byte Bitcoin block-header serialization/deserialization and double-SHA-256;
- compact target conversion, PoW target comparison, and 2016-block retarget arithmetic;
- rust-bitcoin transaction consensus serialization/deserialization and txid/wtxid access;
- Bitcoin P2P message framing, checksum validation, async TCP transport, version/verack handshake, and outbound peer broadcast;
- authenticated LND REST route query and multi-hop payment submission adapter.

## Verification
The GitHub Actions workflow runs web build/tests and Rust workspace tests independently. Results for this commit must be read from the linked Actions run; source pushes alone are not a test result.

## Not accepted as complete
This is not an independent full Bitcoin node and not a self-contained Lightning implementation. Context-aware consensus, script validation, persistent chainstate, full P2P message/state coverage, and live Bitcoin Core/LND regtest interoperability remain acceptance blockers. See PROTOCOL_ACCEPTANCE.md.
