
#[derive(Debug, Clone,Copy)]
pub struct LogRecord {
  pub(crate)file_id:u32,
  pub(crate)offset:u64,
}

pub trait Indexer:Sync + Send{
    fn get(&self, key:Vec<u8>) -> Option<LogRecord>;
    fn put(&self, key:Vec<u8>, pos:LogRecord) -> bool;
    fn delete(&self, key:Vec<u8>) -> bool;
}

pub struct BTree{
    tree:Arc<RwLock<BTreeMap<Vec<u8>,LogRecord>>>,
}

impl BTree{
    pub fn new()->Self{
        BTree{tree:Arc::new(RwLock::new(BTreeMap::new()))}
    }
}

impl Indexer for BTree{
    fn get(&self, key:Vec<u8>) -> Option<LogRecord> {
        let read_guard = self.tree.read();
        read_guard.get(&key).copied()
    }

    fn put(&self, key:Vec<u8>, pos:LogRecord) -> bool {
        let mut write_guard = self.tree.write();
        write_guard.insert(key,pos);
        true
    }

    fn delete(&self, key:Vec<u8>) -> bool {
        let mut write_guard = self.tree.write();
        write_guard.remove(&key).is_some()
    }
}