//! Bitcoin block-header encoding, hashing, and difficulty retarget arithmetic.
use bitcoin::hashes::{sha256d, Hash};
use num_bigint::BigUint;
use num_traits::{ToPrimitive, Zero};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockHeader {
    pub version: i32, pub previous_block_hash: [u8; 32], pub merkle_root: [u8; 32],
    pub time: u32, pub bits: u32, pub nonce: u32,
}
#[derive(Debug, PartialEq, Eq)]
pub enum ConsensusError { HeaderLength, NegativeTarget, ZeroTarget, CompactTargetOverflow, InvalidRetargetParameters }

impl BlockHeader {
    pub const SERIALIZED_LEN: usize = 80;
    pub fn serialize(&self) -> [u8; Self::SERIALIZED_LEN] {
        let mut out = [0u8; Self::SERIALIZED_LEN];
        out[0..4].copy_from_slice(&self.version.to_le_bytes());
        out[4..36].copy_from_slice(&self.previous_block_hash);
        out[36..68].copy_from_slice(&self.merkle_root);
        out[68..72].copy_from_slice(&self.time.to_le_bytes());
        out[72..76].copy_from_slice(&self.bits.to_le_bytes());
        out[76..80].copy_from_slice(&self.nonce.to_le_bytes());
        out
    }
    pub fn deserialize(bytes: &[u8]) -> Result<Self, ConsensusError> {
        if bytes.len() != 80 { return Err(ConsensusError::HeaderLength); }
        Ok(Self {
            version: i32::from_le_bytes(bytes[0..4].try_into().unwrap()),
            previous_block_hash: bytes[4..36].try_into().unwrap(),
            merkle_root: bytes[36..68].try_into().unwrap(),
            time: u32::from_le_bytes(bytes[68..72].try_into().unwrap()),
            bits: u32::from_le_bytes(bytes[72..76].try_into().unwrap()),
            nonce: u32::from_le_bytes(bytes[76..80].try_into().unwrap()),
        })
    }
    pub fn block_hash(&self) -> [u8; 32] { sha256d::Hash::hash(&self.serialize()).to_byte_array() }
    pub fn meets_target(&self) -> Result<bool, ConsensusError> {
        Ok(BigUint::from_bytes_le(&self.block_hash()) <= compact_to_target(self.bits)?)
    }
}

pub fn compact_to_target(compact: u32) -> Result<BigUint, ConsensusError> {
    let size = (compact >> 24) as usize;
    let word = compact & 0x007f_ffff;
    if word != 0 && compact & 0x0080_0000 != 0 { return Err(ConsensusError::NegativeTarget); }
    let overflow = word != 0 && (size > 34 || (word > 0xff && size > 33) || (word > 0xffff && size > 32));
    if overflow { return Err(ConsensusError::CompactTargetOverflow); }
    let target = if size <= 3 { BigUint::from(word >> (8 * (3 - size))) }
        else { BigUint::from(word) << (8 * (size - 3)) };
    if target.is_zero() { return Err(ConsensusError::ZeroTarget); }
    Ok(target)
}

pub fn target_to_compact(target: &BigUint) -> Result<u32, ConsensusError> {
    if target.is_zero() { return Err(ConsensusError::ZeroTarget); }
    let mut size = ((target.bits() + 7) / 8) as usize;
    let mut compact = if size <= 3 {
        (target.to_u32().ok_or(ConsensusError::CompactTargetOverflow)?) << (8 * (3 - size))
    } else {
        (target >> (8 * (size - 3))).to_u32().ok_or(ConsensusError::CompactTargetOverflow)?
    };
    if compact & 0x0080_0000 != 0 { compact >>= 8; size += 1; }
    if size > 255 { return Err(ConsensusError::CompactTargetOverflow); }
    Ok(compact | ((size as u32) << 24))
}

pub fn retarget(previous_bits: u32, actual_timespan: u64, target_timespan: u64, pow_limit: &BigUint) -> Result<u32, ConsensusError> {
    if target_timespan == 0 || pow_limit.is_zero() { return Err(ConsensusError::InvalidRetargetParameters); }
    let previous = compact_to_target(previous_bits)?;
    let elapsed = actual_timespan.clamp((target_timespan / 4).max(1), target_timespan.saturating_mul(4).max(1));
    let next = (previous * BigUint::from(elapsed)) / BigUint::from(target_timespan);
    let capped = if next > *pow_limit { pow_limit.clone() } else { next };
    target_to_compact(&capped)
}


/// Calculate the next block's difficulty bits at a standard retarget boundary.
///
/// This applies the 2016-style interval gate and the fourfold timespan clamp.
/// The caller supplies timestamps from the first and last blocks in the
/// completed interval. Testnet minimum-difficulty exceptions, testnet4,
/// signet/network parameter selection, and contextual header validation are
/// intentionally not inferred here.
pub fn expected_next_work_bits(
    next_height: u32,
    previous_bits: u32,
    first_block_time: u64,
    last_block_time: u64,
    interval: u32,
    target_timespan: u64,
    pow_limit: &BigUint,
) -> Result<u32, ConsensusError> {
    if interval == 0 || target_timespan == 0 || pow_limit.is_zero() {
        return Err(ConsensusError::InvalidRetargetParameters);
    }
    if next_height % interval != 0 {
        return Ok(previous_bits);
    }
    retarget(
        previous_bits,
        last_block_time.saturating_sub(first_block_time),
        target_timespan,
        pow_limit,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn header_is_80_bytes_and_round_trips() {
        let h = BlockHeader { version: 1, previous_block_hash: [0;32], merkle_root: [0x11;32], time: 1_231_006_505, bits: 0x1d00ffff, nonce: 2_083_236_893 };
        let raw = h.serialize();
        assert_eq!(raw.len(), 80);
        assert_eq!(BlockHeader::deserialize(&raw).unwrap(), h);
    }
    #[test]
    fn compact_target_round_trips() {
        assert_eq!(target_to_compact(&compact_to_target(0x1d00ffff).unwrap()).unwrap(), 0x1d00ffff);
    }
    #[test]
    fn retarget_clamps_and_caps() {
        let limit = compact_to_target(0x1d00ffff).unwrap();
        let fast = retarget(0x1c0fffff, 1, 1_209_600, &limit).unwrap();
        assert!(compact_to_target(fast).unwrap() < compact_to_target(0x1c0fffff).unwrap());
        assert_eq!(retarget(0x1d00ffff, u64::MAX, 1_209_600, &limit).unwrap(), 0x1d00ffff);
    }

    #[test]
    fn difficulty_changes_only_at_interval_boundary() {
        let limit = compact_to_target(0x1d00ffff).unwrap();
        let unchanged = expected_next_work_bits(
            2015, 0x1d00ffff, 1_000, 1_100, 2016, 1_209_600, &limit,
        ).unwrap();
        assert_eq!(unchanged, 0x1d00ffff);

        let adjusted = expected_next_work_bits(
            2016, 0x1c0fffff, 1_000, 1_100, 2016, 1_209_600, &limit,
        ).unwrap();
        assert_eq!(
            adjusted,
            retarget(0x1c0fffff, 100, 1_209_600, &limit).unwrap()
        );
    }

    #[test]
    fn zero_interval_is_rejected() {
        let limit = compact_to_target(0x1d00ffff).unwrap();
        assert_eq!(
            expected_next_work_bits(1, 0x1d00ffff, 0, 1, 0, 1_209_600, &limit),
            Err(ConsensusError::InvalidRetargetParameters)
        );
    }
    #[test]
    fn invalid_compact_values_rejected() {
        assert_eq!(compact_to_target(0x1d80ffff), Err(ConsensusError::NegativeTarget));
        assert_eq!(compact_to_target(0), Err(ConsensusError::ZeroTarget));
    }
}
