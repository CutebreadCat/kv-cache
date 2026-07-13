use crate::data::data_file::DataFile;
use crate::data::log_record::LogRecordPos;
use crate::data::log_record::{LogRecord, LogRecordType};
use crate::errors::Errors;
use crate::index::Indexer;
use crate::option::Options;
use anyhow::Result;
use std::collections::HashMap;
use std::sync::RwLock;

pub struct Engine {
    options: Options,
    /// The currently active data file for writing.
    active_file: RwLock<Option<DataFile>>,
    /// Older data files that are read-only.
    older_files: RwLock<HashMap<u32, DataFile>>,
    /// In-memory index.
    index: Box<dyn Indexer>,
}

impl Engine {
    pub fn put(&self, key: &[u8], value: &[u8]) -> Result<()> {
        // Validate key
        if key.is_empty() {
            return Err(Errors::KeyIsEmpty.into());
        }

        // Construct LogRecord
        let log_record = LogRecord {
            key: key.to_vec(),
            value: value.to_vec(),
            record_type: LogRecordType::Normal,
        };

        // Append to the active data file
        let pos = self.append_log_record(&log_record)?;

        // Update the in-memory index
        if !self.index.put(key.to_vec(), pos) {
            return Err(Errors::IndexUpdateFailed.into());
        }

        Ok(())
    }
    pub fn get(&self, key: &[u8]) -> Result<Vec<u8>> {
        if key.is_empty() {
            return Err(Errors::KeyIsEmpty.into());
        }

        let log_record_pos = self
            .index
            .get(key.to_vec())
            .ok_or(Errors::KeyNotFound)?;
        let active_file = self.active_file.read().map_err(|_| Errors::LockPoisoned)?;
        let older_files = self.older_files.read().map_err(|_| Errors::LockPoisoned)?;
        
        let log_record = if let Some(ref af) = *active_file {
            if af.file_id == log_record_pos.file_id {
                af.read_log_record(log_record_pos.offset)?
            } else {
                let df = older_files
                    .get(&log_record_pos.file_id)
                    .ok_or(Errors::DataFileNotFound)?;
                df.read_log_record(log_record_pos.offset)?
            }
        } else {
            return Err(Errors::DataFileNotFound.into());
        };

        if log_record.record_type == LogRecordType::Deleted {
            return Err(Errors::KeyNotFound.into());
        }

        Ok(log_record.value)
    }
    fn append_log_record(&self, log_record: &LogRecord) -> Result<LogRecordPos> {
        let mut active_file = self.active_file.write().map_err(|_| Errors::LockPoisoned)?;
        let mut older_files = self.older_files.write().map_err(|_| Errors::LockPoisoned)?;

        // If there is no active file, create one
        if active_file.is_none() {
            let df = DataFile::open(&self.options.dir_path, 0)?;
            *active_file = Some(df);
        }

        // Encode the log record
        let (enc_record, size) = crate::data::log_record::encode_log_record(log_record);

        // Check if we need to rotate the active file
        {
            let af = active_file.as_ref().unwrap();
            if af.write_off + size > self.options.data_file_size {
                // Sync the current active file
                af.sync()?;

                // Move the active file to older files
                let old_af = active_file.take().unwrap();
                let new_file_id = old_af.file_id + 1;
                older_files.insert(old_af.file_id, old_af);

                // Open a new active data file
                let new_df = DataFile::open(&self.options.dir_path, new_file_id)?;
                *active_file = Some(new_df);
            }
        }

        let af = active_file.as_mut().unwrap();
        let write_off = af.write_off;
        af.write(&enc_record)?;

        // Sync based on user configuration
        if self.options.sync_writes {
            af.sync()?;
        }

        // Build the in-memory index position
        let pos = LogRecordPos {
            file_id: af.file_id,
            offset: write_off,
        };
        Ok(pos)
    }
}
