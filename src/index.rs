use crate::data::log_record::LogRecordPos;
use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};

pub trait Indexer: Sync + Send {
    fn get(&self, key: Vec<u8>) -> Option<LogRecordPos>;
    fn put(&self, key: Vec<u8>, pos: LogRecordPos) -> bool;
    fn delete(&self, key: Vec<u8>) -> bool;
}

pub struct BTree {
    tree: Arc<RwLock<BTreeMap<Vec<u8>, LogRecordPos>>>,
}

impl BTree {
    pub fn new() -> Self {
        BTree {
            tree: Arc::new(RwLock::new(BTreeMap::new())),
        }
    }
}

impl Indexer for BTree {
    fn get(&self, key: Vec<u8>) -> Option<LogRecordPos> {
        let read_guard = self.tree.read().ok()?;
        read_guard.get(&key).copied()
    }

    fn put(&self, key: Vec<u8>, pos: LogRecordPos) -> bool {
        match self.tree.write() {
            Ok(mut guard) => {
                guard.insert(key, pos);
                true
            }
            Err(_) => false,
        }
    }

    fn delete(&self, key: Vec<u8>) -> bool {
        match self.tree.write() {
            Ok(mut guard) => guard.remove(&key).is_some(),
            Err(_) => false,
        }
    }
}
