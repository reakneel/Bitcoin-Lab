//! Protocol primitives used by Bitcoin Lab.
//!
//! Consensus-critical cryptography and transaction encoding use established
//! Bitcoin ecosystem libraries; consensus arithmetic and wire framing are
//! implemented here with explicit byte-level tests. This crate is not, by
//! itself, a complete validating node.

pub mod consensus;
pub mod crypto;
pub mod wire;
