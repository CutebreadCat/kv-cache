pub struct Options {
    pub dir_path: String,
    pub data_file_size: u64,
    pub sync_writes: bool,
}
impl Default for Options {
    fn default() -> Self {
        Options {
            dir_path: std::env::temp_dir()
                .join("bitcask-rs")
                .to_str()
                .unwrap()
                .to_string(),
            data_file_size: 256 * 1024 * 1024,
            sync_writes: false,
        }
    }
}
