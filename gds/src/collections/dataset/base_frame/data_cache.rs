//! FlowQuery DataCache: query-local materialized records and bypass policy.
//! Adapted from Microsoft FlowQuery; MIT notice: ../node/FLOWQUERY-LICENSE.
//! A loader closure supplies the PhysicalNode/PhysicalLink data call (or a
//! provider scan). Runtime arguments/context remain captured by that loader.

use crate::collections::dataframe::{pl::PolarsResult, GDSDataFrame};
use std::collections::HashMap;

#[derive(Default)]
pub struct DataCache {
    cache: HashMap<String, GDSDataFrame>,
    provenance: bool,
}
impl DataCache {
    pub fn new(provenance: bool) -> Self {
        Self {
            provenance,
            ..Self::default()
        }
    }
    pub fn provenance(&self) -> bool {
        self.provenance
    }
    /// has_args corresponds to FQ args !== null, including an empty args map.
    /// Provenance requires a fresh load so row lineage can be attached again.
    pub fn get(
        &mut self,
        key: &str,
        load: impl FnOnce(bool) -> PolarsResult<GDSDataFrame>,
        has_args: bool,
    ) -> PolarsResult<GDSDataFrame> {
        if has_args || self.provenance {
            return load(self.provenance);
        }
        if let Some(records) = self.cache.get(key) {
            return Ok(records.clone());
        }
        let records = load(false)?;
        self.cache.insert(key.to_owned(), records.clone());
        Ok(records)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::pl::{DataFrame, PolarsError};
    use std::cell::Cell;
    fn records() -> GDSDataFrame {
        GDSDataFrame::new(DataFrame::empty())
    }
    #[test]
    fn normal_reads_cache_even_empty_results_and_caches_are_query_local() {
        let calls = Cell::new(0);
        let load = |provenance: bool| {
            assert!(!provenance);
            calls.set(calls.get() + 1);
            Ok(records())
        };
        let mut first = DataCache::default();
        first.get("nodes", load, false).unwrap();
        first.get("nodes", load, false).unwrap();
        assert_eq!(calls.get(), 1);
        first.get("links", load, false).unwrap();
        assert_eq!(calls.get(), 2);
        DataCache::default().get("nodes", load, false).unwrap();
        assert_eq!(calls.get(), 3);
    }
    #[test]
    fn argument_reads_bypass_without_overwriting_the_unparameterized_entry() {
        let mut cache = DataCache::default();
        let calls = Cell::new(0);
        let load = |_| {
            calls.set(calls.get() + 1);
            Ok(records())
        };
        cache.get("nodes", load, false).unwrap();
        cache.get("nodes", load, true).unwrap();
        cache.get("nodes", load, true).unwrap();
        cache
            .get(
                "nodes",
                |_| panic!("ordinary cache entry must remain"),
                false,
            )
            .unwrap();
        assert_eq!(calls.get(), 3);
    }
    #[test]
    fn provenance_always_loads_and_failed_loads_are_retried() {
        let calls = Cell::new(0);
        let mut cache = DataCache::new(true);
        assert!(cache.provenance());
        for _ in 0..2 {
            cache
                .get(
                    "nodes",
                    |provenance| {
                        assert!(provenance);
                        calls.set(calls.get() + 1);
                        Ok(records())
                    },
                    false,
                )
                .unwrap();
        }
        assert_eq!(calls.get(), 2);
        let mut cache = DataCache::default();
        assert!(cache
            .get(
                "nodes",
                |_| Err(PolarsError::ComputeError("load failed".into())),
                false
            )
            .is_err());
        cache.get("nodes", |_| Ok(records()), false).unwrap();
    }
}
