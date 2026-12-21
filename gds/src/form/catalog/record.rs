//! One explicit JSON record of the owner's view. Reading a record never
//! installs definitions, opens a GraphStore or binds an executable Form.
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::PathBuf;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::{DatasetSource, FormCatalogSnapshot};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct CatalogRecord {
    username: String,
    database_id: String,
    saved_at: DateTime<Utc>,
    catalog: FormCatalogSnapshot,
}

pub(crate) struct CatalogFile<'a> {
    base: PathBuf,
    username: &'a str,
    database: &'a str,
}

impl<'a> CatalogFile<'a> {
    pub fn new(base: PathBuf, username: &'a str, database: &'a str) -> Self {
        Self {
            base,
            username,
            database,
        }
    }

    // Only the configured base is trusted. Reject lossy scope names, links
    // and non-directory ancestors even when the destination does not exist.
    fn path(&self, create: bool) -> io::Result<PathBuf> {
        let mut path = self.base.clone();
        if create {
            fs::create_dir_all(&path)?;
        }
        for segment in [self.username, self.database] {
            if segment.is_empty()
                || !segment
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
            {
                return Err(io::ErrorKind::InvalidInput.into());
            }
            path.push(segment);
            if create {
                match fs::create_dir(&path) {
                    Ok(()) => (),
                    Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
                    Err(e) => return Err(e),
                }
            }
            if !fs::symlink_metadata(&path)?.is_dir() {
                return Err(io::ErrorKind::InvalidData.into());
            }
        }
        path.push("form-catalog.json");
        match fs::symlink_metadata(&path) {
            Ok(meta) if meta.is_file() => Ok(path),
            Ok(_) => Err(io::ErrorKind::InvalidData.into()),
            Err(e) if create && e.kind() == io::ErrorKind::NotFound => Ok(path),
            Err(e) => Err(e),
        }
    }

    pub fn read(&self) -> io::Result<Option<CatalogRecord>> {
        let path = match self.path(false) {
            Ok(path) => path,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
        };
        let record: CatalogRecord = serde_json::from_slice(&fs::read(path)?)?;
        if record.username != self.username
            || record.database_id != self.database
            || record.catalog.version != 1
            || record.catalog.entries.is_empty()
        {
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok(Some(record))
    }

    pub fn save(&self, catalog: FormCatalogSnapshot) -> io::Result<CatalogRecord> {
        // Do not replace a previous record when Collections failed inspection.
        if matches!(
            catalog.dataset_source,
            DatasetSource::Unavailable | DatasetSource::Unconfigured
        ) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let path = self.path(true)?;
        let record = CatalogRecord {
            username: self.username.to_owned(),
            database_id: self.database.to_owned(),
            saved_at: Utc::now(),
            catalog,
        };
        let temporary = path.with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
        let mut file = File::create_new(&temporary)?;
        let result = (|| {
            serde_json::to_writer_pretty(&mut file, &record)?;
            file.write_all(b"\n")?;
            file.sync_all()?;
            drop(file);
            fs::rename(&temporary, path)
        })();
        if let Err(e) = result {
            let _ = fs::remove_file(temporary);
            return Err(e);
        }
        Ok(record)
    }
}
