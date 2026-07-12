

pub trait IOManger : Send + Sync{
    fn read(&self, fd: i32, buf: &mut [u8], offset: u64) -> Result<usize>;
    fn write(&self, fd: i32, buf: &[u8]) -> Result<usize>;
    fn sync(&self)-> Result<()>;
    fn size(&self) -> u64;
}
    
   
