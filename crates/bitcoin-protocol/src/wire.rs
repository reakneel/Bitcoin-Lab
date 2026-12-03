//! Bitcoin P2P message framing (network envelope, not a peer implementation yet).
use bitcoin::hashes::{sha256d, Hash};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WireMessage {
    pub magic: [u8; 4],
    pub command: String,
    pub payload: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum WireError {
    InvalidCommand,
    PayloadTooLarge,
    Truncated,
    BadChecksum,
    BadMagic,
}

impl WireMessage {
    pub const HEADER_LEN: usize = 24;
    pub const MAX_PAYLOAD: usize = 4_000_000;

    pub fn encode(&self) -> Result<Vec<u8>, WireError> {
        if self.command.is_empty()
            || self.command.len() > 12
            || !self.command.bytes().all(|b| b.is_ascii_alphanumeric())
        {
            return Err(WireError::InvalidCommand);
        }
        if self.payload.len() > Self::MAX_PAYLOAD {
            return Err(WireError::PayloadTooLarge);
        }
        let mut out = Vec::with_capacity(Self::HEADER_LEN + self.payload.len());
        out.extend_from_slice(&self.magic);
        let mut command = [0u8; 12];
        command[..self.command.len()].copy_from_slice(self.command.as_bytes());
        out.extend_from_slice(&command);
        out.extend_from_slice(&(self.payload.len() as u32).to_le_bytes());
        let checksum = sha256d::Hash::hash(&self.payload).to_byte_array();
        out.extend_from_slice(&checksum[..4]);
        out.extend_from_slice(&self.payload);
        Ok(out)
    }

    pub fn decode(bytes: &[u8], expected_magic: [u8; 4]) -> Result<Self, WireError> {
        if bytes.len() < Self::HEADER_LEN {
            return Err(WireError::Truncated);
        }
        if bytes[..4] != expected_magic {
            return Err(WireError::BadMagic);
        }
        let command_field = &bytes[4..16];
        let end = command_field.iter().position(|b| *b == 0).unwrap_or(12);
        if command_field[end..].iter().any(|b| *b != 0) {
            return Err(WireError::InvalidCommand);
        }
        let command = std::str::from_utf8(&command_field[..end])
            .map_err(|_| WireError::InvalidCommand)?.to_owned();
        if command.is_empty() || !command.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return Err(WireError::InvalidCommand);
        }
        let len = u32::from_le_bytes(bytes[16..20].try_into().unwrap()) as usize;
        if len > Self::MAX_PAYLOAD {
            return Err(WireError::PayloadTooLarge);
        }
        if bytes.len() != Self::HEADER_LEN + len {
            return Err(WireError::Truncated);
        }
        let payload = bytes[Self::HEADER_LEN..].to_vec();
        let checksum = sha256d::Hash::hash(&payload).to_byte_array();
        if checksum[..4] != bytes[20..24] {
            return Err(WireError::BadChecksum);
        }
        Ok(Self { magic: expected_magic, command, payload })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_envelope_round_trip() {
        let message = WireMessage { magic: [0xfa,0xbf,0xb5,0xda], command: "ping".into(), payload: vec![1,2,3,4] };
        let encoded = message.encode().unwrap();
        assert_eq!(WireMessage::decode(&encoded, message.magic).unwrap(), message);
    }

    #[test]
    fn checksum_and_magic_are_enforced() {
        let message = WireMessage { magic: [1,2,3,4], command: "verack".into(), payload: vec![] };
        let mut encoded = message.encode().unwrap();
        encoded[20] ^= 1;
        assert_eq!(WireMessage::decode(&encoded, message.magic), Err(WireError::BadChecksum));
        assert_eq!(WireMessage::decode(&message.encode().unwrap(), [4,3,2,1]), Err(WireError::BadMagic));
    }
}
