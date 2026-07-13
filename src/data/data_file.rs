use crate::data::log_record::LogRecord;
use crate::fio::IOManger;
use anyhow::Result;

pub struct DataFile {
    pub(crate) file_id: u32,
    pub(crate) write_off: u64,
    pub(crate) io_manager: Box<dyn IOManger>,
}

impl DataFile {
    pub fn open(_dir_path: &str, _file_id: u32) -> Result<Self> {
        todo!()
    }

    pub fn read_log_record(&self, _offset: u64) -> Result<LogRecord> {
        todo!()
    }

    pub fn write(&mut self, _buf: &[u8]) -> Result<()> {
        todo!()
    }

    pub fn sync(&self) -> Result<()> {
        todo!()
    }
}
