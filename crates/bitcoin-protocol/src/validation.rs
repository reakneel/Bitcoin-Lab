//! Transaction input-script verification using rust-bitcoin optional
//! Bitcoin Core libconsensus binding.
//!
//! This validates each input against its supplied previous output. It does
//! NOT validate block structure, UTXO existence/history, coinbase maturity,
//! fees, lock-time context, or chain-level consensus rules. Callers must
//! resolve each prevout from a validated chainstate and choose activation-
//! appropriate script flags for the block height.
use bitcoin::{
    consensus::validation::{verify_transaction_with_flags, TxVerifyError},
    OutPoint, Transaction, TxOut,
};

/// Verify every transaction input against its previous output.
///
/// The prevout callback must return each spent output exactly once and must
/// be backed by the caller chainstate. Flags are Bitcoin Core script
/// verification flags for the applicable network and block height.
pub fn verify_inputs_with_flags<F>(
    transaction: &Transaction,
    mut prevout: F,
    flags: u32,
) -> Result<(), TxVerifyError>
where
    F: FnMut(&OutPoint) -> Option<TxOut>,
{
    verify_transaction_with_flags(transaction, &mut prevout, flags)

    #[test]
    fn op_true_prevout_passes_core_script_engine() {
        let tx = Transaction {
            version: Version::TWO,
            lock_time: LockTime::ZERO,
            input: vec![TxIn {
                previous_output: OutPoint::null(),
                script_sig: ScriptBuf::new(),
                sequence: Sequence::MAX,
                witness: Witness::new(),
            }],
            output: vec![TxOut {
                value: Amount::ZERO,
                script_pubkey: ScriptBuf::new(),
            }],
        };
        let prevout = TxOut {
            value: Amount::ZERO,
            script_pubkey: ScriptBuf::from_bytes(vec![0x51]),
        };

        verify_inputs_with_flags(&tx, |_| Some(prevout.clone()), 0)
            .expect("OP_TRUE spend is valid under the selected script flags");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bitcoin::{
        absolute::LockTime, transaction::Version, Amount, ScriptBuf, Sequence, TxIn, Witness,
    };

    #[test]
    fn missing_prevout_is_rejected_before_script_execution() {
        let tx = Transaction {
            version: Version::TWO,
            lock_time: LockTime::ZERO,
            input: vec![TxIn {
                previous_output: OutPoint::null(),
                script_sig: ScriptBuf::new(),
                sequence: Sequence::MAX,
                witness: Witness::new(),
            }],
            output: vec![TxOut {
                value: Amount::ZERO,
                script_pubkey: ScriptBuf::new(),
            }],
        };

        let result = verify_inputs_with_flags(&tx, |_| None, 0);
        assert!(matches!(result, Err(TxVerifyError::UnknownSpentOutput(_))));
    }
}
