use crate::errors::Errors;
use anyhow::Result;
use std::fs::{File, OpenOptions};
use std::sync::{Arc, RwLock};

pub trait IOManger: Send + Sync {
    fn read(&self, fd: i32, buf: &mut [u8], offset: u64) -> Result<usize>;
    fn write(&self, fd: i32, buf: &[u8]) -> Result<usize>;
    fn sync(&self) -> Result<()>;
    fn size(&self) -> u64;
}

pub struct FileIO {
    fd: Arc<RwLock<File>>,
}

impl FileIO {
    pub fn new(filename: &str) -> Result<Self> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .append(true)
            .open(filename)
            .map_err(|_| Errors::FailedToOpenDataFile)?;
        Ok(FileIO {
            fd: Arc::new(RwLock::new(file)),
        })
    }
}

#[cfg(unix)]
impl IOManger for FileIO {
    fn read(&self, _fd: i32, buf: &mut [u8], offset: u64) -> Result<usize> {
        use std::os::unix::fs::FileExt;
        let read_guard = self.fd.read().map_err(|_| Errors::FailedReadFromDataFile)?;
        read_guard
            .read_at(buf, offset)
            .map_err(|_| Errors::FailedReadFromDataFile.into())
    }

    fn write(&self, _fd: i32, buf: &[u8]) -> Result<usize> {
        use std::io::Write;
        let mut write_guard = self.fd.write().map_err(|_| Errors::FailedWriteToDataFile)?;
        (&mut *write_guard)
            .write(buf)
            .map_err(|_| Errors::FailedWriteToDataFile.into())
    }

    fn sync(&self) -> Result<()> {
        let read_guard = self.fd.read().map_err(|_| Errors::FailedSyncDataFile)?;
        read_guard
            .sync_all()
            .map_err(|_| Errors::FailedSyncDataFile.into())
    }

    fn size(&self) -> u64 {
        match self.fd.read() {
            Ok(guard) => guard.metadata().map(|m| m.len()).unwrap_or(0),
            Err(_) => 0,
        }
    }
}
