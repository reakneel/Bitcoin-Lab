//! Consensus-sensitive transaction and block validation through Bitcoin Core.
//!
//! The Core node owns the active chainstate and applies its current network
//! rules. Mempool acceptance includes consensus checks and local policy; block
//! submission invokes full contextual block validation. Neither operation is
//! reimplemented in this crate.
use serde_json::Value;
use crate::core_rpc::{CoreRpcClient, CoreRpcError};

/// Ask the connected Bitcoin Core node to validate a raw transaction against
/// its active UTXO set and mempool policy.
pub async fn test_transaction(
    core: &CoreRpcClient,
    raw_transaction_hex: &str,
) -> Result<Value, CoreRpcError> {
    core.test_mempool_accept(&[raw_transaction_hex.to_owned()]).await
}

/// Submit a serialized block to Bitcoin Core for contextual validation.
/// A null result means accepted; a string describes a rejection.
pub async fn submit_block(
    core: &CoreRpcClient,
    raw_block_hex: &str,
) -> Result<Value, CoreRpcError> {
    core.submit_block(raw_block_hex).await
}
