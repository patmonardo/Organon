//! A persistent, single-table graph Node store backed by Polars Parquet.
//!
//! This is the first CRUD slice: mutations replace whole rows by `id` and
//! reads can be fed into the existing GQL matcher. It does not yet implement
//! FlowQuery's write-set, transactions, or Cypher write clauses. Node mutation
//! does not check Links held by a separate LinkStore.

use std::path::{Path, PathBuf};

use crate::collections::dataframe::{col, lit, GDSDataFrame};
use crate::collections::dataset::node::object::NodeObject;
use crate::collections::io::parquet;

/// One Parquet table of graph nodes. Mutations require the original schema.
pub struct NodeStore {
    path: PathBuf,
    nodes: GDSDataFrame,
}

impl NodeStore {
    /// Create a new store with the supplied empty schema, refusing overwrite.
    pub fn create(
        path: impl AsRef<Path>,
        empty: GDSDataFrame,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let path = path.as_ref().to_path_buf();
        if path.exists() {
            return Err("node store already exists".into());
        }
        if empty.row_count() != 0 {
            return Err("initial node table must be empty".into());
        }
        NodeObject::new(empty.clone())?;
        parquet::write_table(&path, &empty)?;
        Ok(Self { path, nodes: empty })
    }

    pub fn open(path: impl AsRef<Path>) -> Result<Self, Box<dyn std::error::Error>> {
        let path = path.as_ref().to_path_buf();
        let nodes = parquet::read_table(&path)?;
        NodeObject::new(nodes.clone())?;
        Ok(Self { path, nodes })
    }

    pub fn nodes(&self) -> &GDSDataFrame {
        &self.nodes
    }

    fn save(&mut self, nodes: GDSDataFrame) -> Result<(), Box<dyn std::error::Error>> {
        NodeObject::new(nodes.clone())?;
        let temporary = self
            .path
            .with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
        let result = (|| {
            parquet::write_table(&temporary, &nodes)?;
            std::fs::rename(&temporary, &self.path)?;
            Ok::<_, Box<dyn std::error::Error>>(())
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(&temporary);
        }
        result?;
        self.nodes = nodes;
        Ok(())
    }

    /// Insert one row. Duplicate and null IDs are refused.
    pub fn insert(&mut self, row: &GDSDataFrame) -> Result<(), Box<dyn std::error::Error>> {
        if row.row_count() != 1 {
            return Err("insert requires one row".into());
        }
        self.save(self.nodes.vstack(row)?)
    }

    /// Replace one existing row, retaining its ID.
    pub fn update(
        &mut self,
        id: &str,
        row: &GDSDataFrame,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if row.row_count() != 1 || row.get_column("id")?.str()?.get(0) != Some(id) {
            return Err("replacement must have the same id and exactly one row".into());
        }
        if NodeObject::new(self.nodes.clone())?.get(id)?.is_none() {
            return Err("node does not exist".into());
        }
        let remaining = self.nodes.filter(col("id").neq(lit(id.to_owned())))?;
        self.save(remaining.vstack(row)?)
    }

    pub fn delete(&mut self, id: &str) -> Result<(), Box<dyn std::error::Error>> {
        if NodeObject::new(self.nodes.clone())?.get(id)?.is_none() {
            return Err("node does not exist".into());
        }
        self.save(self.nodes.filter(col("id").neq(lit(id.to_owned())))?)
    }
}
