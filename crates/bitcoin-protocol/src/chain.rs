//! Reorg-aware active-chain tracker backed by Bitcoin Core RPC.
//!
//! The node remains authoritative for block validity and chain selection.
//! This module observes its active tip and emits connected/disconnected block
//! paths; it is not an independent chain-selection implementation.
use std::{fs, io, path::Path};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::core_rpc::{CoreRpcClient, CoreRpcError};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockRef {
    pub height: u64,
    pub hash: String,
    pub previous_block_hash: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChainUpdate {
    pub fork_height: u64,
    /// Disconnected blocks, newest first.
    pub disconnected: Vec<BlockRef>,
    /// Connected blocks, oldest first.
    pub connected: Vec<BlockRef>,
    pub tip: BlockRef,
}

#[derive(Debug, Error)]
pub enum ChainError {
    #[error(transparent)]
    Rpc(#[from] CoreRpcError),
    #[error("invalid Bitcoin Core chain response: {0}")]
    InvalidResponse(&'static str),
    #[error("no common ancestor found within retained chain history")]
    DeepReorganization,
    #[error("chain ancestry scan exceeded configured maximum")]
    ScanLimit,
    #[error("invalid local chain tracker configuration")]
    InvalidConfiguration,
    #[error("connected branch does not extend its declared fork point")]
    InvalidBranch,
    #[error("chain index storage I/O error: {0}")]
    StorageIo(#[from] io::Error),
    #[error("chain index storage encoding error: {0}")]
    StorageEncoding(#[from] serde_json::Error),
    #[error("unsupported or corrupt chain index file")]
    CorruptStore,
}

#[derive(Debug, Serialize, Deserialize)]
struct ChainStore { version: u32, history: Vec<BlockRef> }

fn is_hash(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn valid_history(history: &[BlockRef]) -> bool {
    if history.is_empty() { return true; }
    if history.iter().any(|b| !is_hash(&b.hash)) { return false; }
    for pair in history.windows(2) {
        if pair[1].height != pair[0].height + 1
            || pair[1].previous_block_hash.as_deref() != Some(pair[0].hash.as_str()) { return false; }
    }
    history.first().is_some_and(|first| {
        if first.height == 0 { first.previous_block_hash.is_none() }
        else { first.previous_block_hash.as_ref().is_some_and(|h| is_hash(h)) }
    })
}

pub struct ChainTracker {
    recent: Vec<BlockRef>,
    max_history: usize,
    max_scan: usize,
}

impl ChainTracker {
    pub fn new(max_history: usize, max_scan: usize) -> Result<Self, ChainError> {
        if max_history == 0 || max_scan == 0 {
            return Err(ChainError::InvalidConfiguration);
        }
        Ok(Self { recent: Vec::new(), max_history, max_scan })
    }

    /// Open a persisted bounded header index. Corrupt or non-contiguous stores are rejected.
    pub fn open(path: impl AsRef<Path>, max_history: usize, max_scan: usize) -> Result<Self, ChainError> {
        let mut tracker = Self::new(max_history, max_scan)?;
        let path = path.as_ref();
        if path.exists() {
            let store: ChainStore = serde_json::from_slice(&fs::read(path)?)?;
            if store.version != 1 || store.history.len() > max_history || !valid_history(&store.history) {
                return Err(ChainError::CorruptStore);
            }
            tracker.recent = store.history;
        }
        Ok(tracker)
    }

    /// Persist the bounded header window with a temp-file + rename sequence.
    pub fn persist(&self, path: impl AsRef<Path>) -> Result<(), ChainError> {
        use std::io::Write;
        let path = path.as_ref();
        let parent = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
        fs::create_dir_all(parent)?;
        let bytes = serde_json::to_vec(&ChainStore { version: 1, history: self.recent.clone() })?;
        let mut temp = tempfile::NamedTempFile::new_in(parent)?;
        temp.write_all(&bytes)?;
        temp.as_file().sync_all()?;
        temp.persist(path).map_err(|error| ChainError::StorageIo(error.error))?;
        if let Ok(directory) = fs::File::open(parent) { let _ = directory.sync_all(); }
        Ok(())
    }

    /// Reconcile with Bitcoin Core and persist even on initial bootstrap.
    pub async fn sync_persisted(&mut self, core: &CoreRpcClient, path: impl AsRef<Path>) -> Result<Option<ChainUpdate>, ChainError> {
        let update = self.sync(core).await?;
        self.persist(path)?;
        Ok(update)
    }

    pub fn tip(&self) -> Option<&BlockRef> {
        self.recent.last()
    }

    pub fn history(&self) -> &[BlockRef] {
        &self.recent
    }

    async fn fetch_block_ref(
        core: &CoreRpcClient,
        requested_hash: &str,
    ) -> Result<BlockRef, ChainError> {
        let header = core.get_block_header(requested_hash, true).await?;
        let hash = header["hash"].as_str()
            .ok_or(ChainError::InvalidResponse("header hash missing"))?;
        if hash != requested_hash {
            return Err(ChainError::InvalidResponse("header hash mismatch"));
        }
        let height = header["height"].as_u64()
            .ok_or(ChainError::InvalidResponse("header height missing"))?;
        let previous_block_hash = header["previousblockhash"].as_str().map(str::to_owned);
        Ok(BlockRef { height, hash: hash.to_owned(), previous_block_hash })
    }

    /// Read the active chain tip and reconcile it with the retained history.
    /// The first call bootstraps at the current tip and returns no update.
    pub async fn sync(
        &mut self,
        core: &CoreRpcClient,
    ) -> Result<Option<ChainUpdate>, ChainError> {
        let info = core.get_blockchain_info().await?;
        let height = info["blocks"].as_u64()
            .ok_or(ChainError::InvalidResponse("chain height missing"))?;
        let hash = info["bestblockhash"].as_str()
            .ok_or(ChainError::InvalidResponse("best block hash missing"))?;
        let tip = Self::fetch_block_ref(core, hash).await?;
        if tip.height != height {
            return Err(ChainError::InvalidResponse("tip height does not match chain height"));
        }

        if self.recent.is_empty() {
            let mut cursor = tip;
            let mut history_reversed = vec![cursor.clone()];
            while history_reversed.len() < self.max_history
                && history_reversed.len() < self.max_scan
                && cursor.height > 0 {
                let previous = cursor.previous_block_hash.as_deref()
                    .ok_or(ChainError::InvalidResponse("non-genesis block has no parent"))?;
                let parent = Self::fetch_block_ref(core, previous).await?;
                if parent.height + 1 != cursor.height {
                    return Err(ChainError::InvalidResponse("non-contiguous bootstrap history"));
                }
                cursor = parent;
                history_reversed.push(cursor.clone());
            }
            history_reversed.reverse();
            self.recent = history_reversed;
            return Ok(None);
        }
        if self.recent.last().is_some_and(|known| known.hash == tip.hash) {
            return Ok(None);
        }

        let mut cursor = tip;
        let mut connected_reversed = Vec::new();
        let mut scanned = 0usize;
        let ancestor_hash = loop {
            if self.recent.iter().any(|known| known.hash == cursor.hash) {
                break cursor.hash.clone();
            }
            connected_reversed.push(cursor.clone());
            if cursor.height == 0 {
                return Err(ChainError::DeepReorganization);
            }
            if scanned >= self.max_scan {
                return Err(ChainError::ScanLimit);
            }
            let previous = cursor.previous_block_hash.as_deref()
                .ok_or(ChainError::InvalidResponse("non-genesis block has no parent"))?;
            let parent = Self::fetch_block_ref(core, previous).await?;
            if parent.height + 1 != cursor.height {
                return Err(ChainError::InvalidResponse("non-contiguous active-chain ancestry"));
            }
            cursor = parent;
            scanned += 1;
        };

        connected_reversed.reverse();
        self.apply_branch(&ancestor_hash, connected_reversed).map(Some)
    }

    fn apply_branch(
        &mut self,
        ancestor_hash: &str,
        connected: Vec<BlockRef>,
    ) -> Result<ChainUpdate, ChainError> {
        let ancestor_index = self.recent.iter()
            .position(|point| point.hash == ancestor_hash)
            .ok_or(ChainError::DeepReorganization)?;
        let ancestor = self.recent[ancestor_index].clone();

        let mut expected_parent = ancestor.hash.clone();
        let mut expected_height = ancestor.height + 1;
        for block in &connected {
            if block.height != expected_height
                || block.previous_block_hash.as_deref() != Some(expected_parent.as_str())
            {
                return Err(ChainError::InvalidBranch);
            }
            expected_parent = block.hash.clone();
            expected_height += 1;
        }

        let disconnected = self.recent[ancestor_index + 1..]
            .iter().rev().cloned().collect::<Vec<_>>();
        self.recent.truncate(ancestor_index + 1);
        self.recent.extend(connected.iter().cloned());
        if self.recent.len() > self.max_history {
            let remove = self.recent.len() - self.max_history;
            self.recent.drain(0..remove);
        }
        let tip = self.recent.last().cloned().ok_or(ChainError::DeepReorganization)?;

        Ok(ChainUpdate {
            fork_height: ancestor.height,
            disconnected,
            connected,
            tip,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(height: u64, hash: &str, parent: Option<&str>) -> BlockRef {
        BlockRef {
            height,
            hash: hash.to_owned(),
            previous_block_hash: parent.map(str::to_owned),
        }
    }

    #[test]
    fn reorganization_emits_disconnected_and_connected_paths() {
        let mut tracker = ChainTracker::new(16, 128).unwrap();
        tracker.recent = vec![
            block(0, "genesis", None),
            block(1, "a1", Some("genesis")),
            block(2, "a2", Some("a1")),
        ];

        let update = tracker.apply_branch("a1", vec![
            block(2, "b2", Some("a1")),
            block(3, "b3", Some("b2")),
        ]).unwrap();

        assert_eq!(update.fork_height, 1);
        assert_eq!(update.disconnected.iter().map(|b| b.hash.as_str()).collect::<Vec<_>>(), vec!["a2"]);
        assert_eq!(update.connected.iter().map(|b| b.hash.as_str()).collect::<Vec<_>>(), vec!["b2", "b3"]);
        assert_eq!(update.tip.hash, "b3");
    }

    #[test]
    fn branch_with_wrong_parent_is_rejected_without_mutating_history() {
        let mut tracker = ChainTracker::new(16, 128).unwrap();
        tracker.recent = vec![
            block(0, "genesis", None),
            block(1, "a1", Some("genesis")),
        ];
        let before = tracker.history().to_vec();
        let result = tracker.apply_branch("a1", vec![block(2, "wrong", Some("other"))]);
        assert!(matches!(result, Err(ChainError::InvalidBranch)));
        assert_eq!(tracker.history().to_vec(), before);
    }

    #[test]
    fn persisted_history_round_trips_and_rejects_corruption() {
        let dir = std::env::temp_dir().join(format!("bitcoin-lab-chain-{}", std::process::id()));
        let path = dir.join("active-chain.json");
        let mut tracker = ChainTracker::new(8, 64).unwrap();
        let genesis = "0".repeat(64);
        let block1 = "1".repeat(64);
        tracker.recent = vec![block(0, &genesis, None), block(1, &block1, Some(&genesis))];
        tracker.persist(&path).unwrap();
        let reopened = ChainTracker::open(&path, 8, 64).unwrap();
        assert_eq!(reopened.history(), tracker.history());
        tracker.recent.push(block(2, &"2".repeat(64), Some(&block1)));
        tracker.persist(&path).unwrap();
        let replaced = ChainTracker::open(&path, 8, 64).unwrap();
        assert_eq!(replaced.history(), tracker.history());
        fs::write(&path, br#"{"version":99,"history":[]}"#).unwrap();
        assert!(matches!(ChainTracker::open(&path, 8, 64), Err(ChainError::CorruptStore)));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn persisted_history_rejects_non_hex_block_hashes() {
        let dir = std::env::temp_dir().join(format!("bitcoin-lab-chain-hex-{}", std::process::id()));
        let path = dir.join("active-chain.json");
        fs::create_dir_all(&dir).unwrap();
        let invalid = ChainStore { version: 1, history: vec![
            block(0, &"z".repeat(64), None),
        ]};
        fs::write(&path, serde_json::to_vec(&invalid).unwrap()).unwrap();
        assert!(matches!(ChainTracker::open(&path, 8, 64), Err(ChainError::CorruptStore)));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn persisted_history_must_be_contiguous() {
        let dir = std::env::temp_dir().join(format!("bitcoin-lab-chain-invalid-{}", std::process::id()));
        let path = dir.join("active-chain.json");
        fs::create_dir_all(&dir).unwrap();
        let invalid = ChainStore { version: 1, history: vec![
            block(4, &"4".repeat(64), Some(&"3".repeat(64))),
            block(6, &"6".repeat(64), Some(&"5".repeat(64))),
        ]};
        fs::write(&path, serde_json::to_vec(&invalid).unwrap()).unwrap();
        assert!(matches!(ChainTracker::open(&path, 8, 64), Err(ChainError::CorruptStore)));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn history_is_bounded_after_extension() {
        let mut tracker = ChainTracker::new(2, 128).unwrap();
        tracker.recent = vec![block(0, "genesis", None)];
        let update = tracker.apply_branch("genesis", vec![
            block(1, "a1", Some("genesis")),
            block(2, "a2", Some("a1")),
        ]).unwrap();
        assert_eq!(tracker.history().len(), 2);
        assert_eq!(tracker.tip().unwrap().hash, "a2");
        assert_eq!(update.connected.len(), 2);
    }
}
