//! Persistent Link rows over a Polars Parquet table.
//!
//! Each write validates link identity and endpoints against the supplied Node
//! snapshot. This is a single-writer CRUD slice, not a transaction manager.

use crate::collections::dataframe::{col, lit, GDSDataFrame};
use crate::collections::dataset::base_frame::kg::KnowledgeGraph;
use crate::collections::dataset::link::object::LinkObject;
use crate::collections::io::parquet;
use std::path::{Path, PathBuf};

pub struct LinkStore {
    path: PathBuf,
    links: GDSDataFrame,
}

impl LinkStore {
    pub fn create(
        path: impl AsRef<Path>,
        empty: GDSDataFrame,
        nodes: &GDSDataFrame,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let path = path.as_ref().to_path_buf();
        if path.exists() {
            return Err("link store already exists".into());
        }
        if empty.row_count() != 0 {
            return Err("initial link table must be empty".into());
        }
        KnowledgeGraph::new(nodes.clone(), empty.clone())?;
        parquet::write_table(&path, &empty)?;
        Ok(Self { path, links: empty })
    }

    pub fn open(
        path: impl AsRef<Path>,
        nodes: &GDSDataFrame,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let path = path.as_ref().to_path_buf();
        let links = parquet::read_table(&path)?;
        KnowledgeGraph::new(nodes.clone(), links.clone())?;
        Ok(Self { path, links })
    }

    pub fn links(&self) -> &GDSDataFrame {
        &self.links
    }

    fn save(
        &mut self,
        links: GDSDataFrame,
        nodes: &GDSDataFrame,
    ) -> Result<(), Box<dyn std::error::Error>> {
        KnowledgeGraph::new(nodes.clone(), links.clone())?;
        let temporary = self
            .path
            .with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
        let result = (|| {
            parquet::write_table(&temporary, &links)?;
            std::fs::rename(&temporary, &self.path)?;
            Ok::<_, Box<dyn std::error::Error>>(())
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(&temporary);
        }
        result?;
        self.links = links;
        Ok(())
    }

    pub fn insert(
        &mut self,
        row: &GDSDataFrame,
        nodes: &GDSDataFrame,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if row.row_count() != 1 {
            return Err("insert requires one row".into());
        }
        self.save(self.links.vstack(row)?, nodes)
    }

    pub fn update(
        &mut self,
        id: &str,
        row: &GDSDataFrame,
        nodes: &GDSDataFrame,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if row.row_count() != 1 || row.get_column("id")?.str()?.get(0) != Some(id) {
            return Err("replacement must have the same id and exactly one row".into());
        }
        if LinkObject::new(self.links.clone())?.get(id)?.is_none() {
            return Err("link does not exist".into());
        }
        let remaining = self.links.filter(col("id").neq(lit(id.to_owned())))?;
        self.save(remaining.vstack(row)?, nodes)
    }

    pub fn delete(
        &mut self,
        id: &str,
        nodes: &GDSDataFrame,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if LinkObject::new(self.links.clone())?.get(id)?.is_none() {
            return Err("link does not exist".into());
        }
        self.save(self.links.filter(col("id").neq(lit(id.to_owned())))?, nodes)
    }
}
