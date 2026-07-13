// errors.rs
use thiserror::Error;

#[derive(Error, Debug)]
pub enum Errors {
    #[error("failed to open data file")]
    FailedToOpenDataFile,

    #[error("failed to read from data file")]
    FailedReadFromDataFile,

    #[error("failed to write to data file")]
    FailedWriteToDataFile,

    #[error("failed to sync data file")]
    FailedSyncDataFile,

    #[error("the key is empty")]
    KeyIsEmpty,

    #[error("failed to update index")]
    IndexUpdateFailed,

    #[error("key not found in database")]
    KeyNotFound,

    #[error("data file is not found")]
    DataFileNotFound,

    #[error("lock is poisoned")]
    LockPoisoned,
}

pub type Result<T> = std::result::Result<T, Errors>;
