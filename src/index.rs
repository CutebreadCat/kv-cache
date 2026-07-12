use fio::IOManger;

pub struct FileIO {
    fd:Arc<RwLock<File>>,
}

impl FileIO {
    pub fn new(filename: &str) -> Result<Self> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .append(true)
            .open(filename)
            .map_err(|_| Errors::FailedToOpenDataFile())?;
            Ok(FileIO{fd:Arc::new(RwLock::new(file))})
        }
    }

impl IOManger for FileIO{

    fn read(&self, fd: i32, buf: &mut [u8], offset: u64) -> Result<usize> {
       let read_guard = self.fd.read();
       read_guard.read_at(buf, offset).map_err(|_| Errors::FailedToReadDataFile())
    }
    fn write(&self,  buf: &[u8]) -> Result<usize> {
        let write_guard = self.fd.write();
        write_guard.write(buf).map_err(|_| Errors::FailedToWriteDataFile())
    }
    fn sync(&self)-> Result<()> {
        let read_guard = self.fd.read();
        read_guard.sync_all().map_err(|_| Errors::FailedToSyncDataFile())
    }
    fn size(&self) -> u64 {
        let read_guard = self.fd.read();
        read_guard.metadata().map(|m| m.len()).unwrap_or(0)
    }


}