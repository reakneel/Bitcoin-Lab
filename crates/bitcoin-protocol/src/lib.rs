//! Protocol primitives used by Bitcoin Lab.
//!
//! This crate deliberately delegates consensus-critical curve operations and
//! Bitcoin consensus serialization to audited ecosystem libraries. It does
//! not claim to be a standalone full node.

pub mod crypto;
pub mod wire;
