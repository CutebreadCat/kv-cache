#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogRecordType {
    Normal,
    Deleted,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogRecord {
    pub key: Vec<u8>,
    pub value: Vec<u8>,
    pub record_type: LogRecordType,
}

#[derive(Debug, Clone, Copy)]
pub struct LogRecordPos {
    pub(crate) file_id: u32,
    pub(crate) offset: u64,
}

pub fn encode_log_record(record: &LogRecord) -> (Vec<u8>, u64) {
    let mut buf = Vec::new();
    buf.push(record.record_type as u8);
    buf.extend_from_slice(&(record.key.len() as u32).to_be_bytes());
    buf.extend_from_slice(&(record.value.len() as u32).to_be_bytes());
    buf.extend_from_slice(&record.key);
    buf.extend_from_slice(&record.value);
    let size = buf.len() as u64;
    (buf, size)
}
