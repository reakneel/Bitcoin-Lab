//! Canonical Bitcoin transaction consensus serialization through rust-bitcoin.
use bitcoin::{consensus::{deserialize, encode::Error, serialize}, Transaction, Txid, Wtxid};

pub fn decode_transaction(bytes: &[u8]) -> Result<Transaction, Error> {
    deserialize(bytes)
}

pub fn encode_transaction(transaction: &Transaction) -> Vec<u8> {
    serialize(transaction)
}

pub fn transaction_id(transaction: &Transaction) -> Txid {
    transaction.compute_txid()
}

pub fn witness_transaction_id(transaction: &Transaction) -> Wtxid {
    transaction.compute_wtxid()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Bitcoin genesis coinbase transaction (canonical consensus serialization).
    const GENESIS_COINBASE: &str = concat!(
        "01000000010000000000000000000000000000000000000000000000000000000000000000",
        "ffffffff4d04ffff001d0104455468652054696d65732030332f4a616e2f3230303920",
        "4368616e63656c6c6f72206f6e206272696e6b206f66207365636f6e64206261696c6f",
        "757420666f722062616e6b73ffffffff0100f2052a01000000434104678afdb0fe554827",
        "1967f1a67130b7105cd6a828e03909a67962e0ea1f61deb649f6bc3f4cef38c4f35504e",
        "51ec112de5c384df7ba0b8d578a4c702b6bf11d5fac00000000"
    );

    fn from_hex(s: &str) -> Vec<u8> {
        s.as_bytes().chunks_exact(2).map(|p| {
            u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap()
        }).collect()
    }

    #[test]
    fn genesis_transaction_round_trips_consensus_bytes() {
        let raw = from_hex(GENESIS_COINBASE);
        let tx = decode_transaction(&raw).expect("genesis transaction parses");
        assert_eq!(encode_transaction(&tx), raw);
        assert_eq!(transaction_id(&tx).to_string(), "4a5e1e4baab89f3a32518a88c31bc87f618f76673e2cc77ab2127b7afdeda33b");
    }
}
