//! BaseFrame's Node Component.

use std::collections::BTreeMap;

use crate::collections::dataframe::pl::AnyValue;
use crate::collections::dataframe::GDSDataFrame;

pub(crate) struct KeyedColumn {
    pub data_type: String,
    pub values: BTreeMap<String, Option<String>>,
}

/// Owns the DataFrame appearance of a BaseFrame stage.
#[derive(Clone)]
pub struct Node {
    dataframe: GDSDataFrame,
}

impl Node {
    pub(crate) fn new(dataframe: GDSDataFrame) -> Self {
        Self { dataframe }
    }

    pub fn dataframe(&self) -> &GDSDataFrame {
        &self.dataframe
    }

    pub fn row_count(&self) -> usize {
        self.dataframe.row_count()
    }

    pub fn column_names(&self) -> Vec<String> {
        self.dataframe.column_names()
    }

    pub fn fingerprint(&self) -> String {
        self.dataframe.fingerprint()
    }

    /// Read an attribute by unique text key, retaining nulls and the column's type.
    pub(crate) fn keyed_column(&self, key: &str, attribute: &str) -> Result<KeyedColumn, String> {
        let keys = self.dataframe.get_column(key).map_err(|error| error.to_string())?;
        let keys = keys.str().map_err(|error| error.to_string())?;
        let column = self
            .dataframe
            .get_column(attribute)
            .map_err(|error| error.to_string())?;
        let mut values = BTreeMap::new();
        for (row, id) in keys.into_iter().enumerate() {
            let id = id.ok_or_else(|| format!("a realized row has no `{key}`"))?;
            let value = match column.get(row).map_err(|error| error.to_string())? {
                AnyValue::Null => None,
                AnyValue::String(text) => Some(text.to_owned()),
                AnyValue::StringOwned(text) => Some(text.to_string()),
                other => Some(other.to_string()),
            };
            if values.insert(id.to_owned(), value).is_some() {
                return Err(format!("key `{id}` occurs more than once in `{key}`"));
            }
        }
        Ok(KeyedColumn {
            data_type: column.dtype().to_string(),
            values,
        })
    }

    pub(crate) fn into_dataframe(self) -> GDSDataFrame {
        self.dataframe
    }
}
