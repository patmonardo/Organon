//! Query-local table and keyed read cache. Adapted from FlowQuery DataCache
//! and graph/source_context.ts RowCache. MIT notice in ../node/FLOWQUERY-LICENSE.
use super::source_provider::{
    EndpointSide, LinkScanRequest, NodeScanRequest, PredicateOperator, SourceArguments,
    SourcePredicate, SourceValue,
};
use crate::collections::dataframe::{
    pl::{IdxCa, IdxSize, PolarsResult},
    GDSDataFrame,
};
use hashlink::LinkedHashMap;
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

#[derive(Clone, Copy, Debug, Default)]
pub struct CacheStats {
    pub hits: usize,
    pub misses: usize,
    pub evictions: usize,
    /// Retained rows, counting an empty result as one.
    pub weight: usize,
}

#[derive(Hash, Eq, PartialEq)]
pub(super) enum Argument {
    Number(u64),
    String(String),
    Bool(bool),
}

impl From<&SourceValue> for Argument {
    fn from(value: &SourceValue) -> Self {
        match value {
            SourceValue::String(v) => Self::String(v.clone()),
            SourceValue::Number(v) => Self::Number(v.to_bits()),
            SourceValue::Bool(v) => Self::Bool(*v),
        }
    }
}

// Hash the exact request, including scalar types. A restricted neighborhood
// must never satisfy an expansion with a different predicate.
#[derive(Hash, Eq, PartialEq)]
pub(super) enum PredicateKey {
    And(Vec<Self>),
    Compare(PredicateOperator, String, Argument),
    In(String, Vec<Argument>),
}
impl From<&SourcePredicate> for PredicateKey {
    fn from(predicate: &SourcePredicate) -> Self {
        match predicate {
            SourcePredicate::And(terms) => Self::And(terms.iter().map(Self::from).collect()),
            SourcePredicate::Compare {
                op,
                property,
                value,
            } => Self::Compare(*op, property.clone(), value.into()),
            SourcePredicate::In { property, values } => Self::In(
                property.clone(),
                values.iter().map(Argument::from).collect(),
            ),
        }
    }
}

/// A resolver owns one immutable provider pair. The operation identifies
/// which member serves the read. Catalog reads have separate table keys.
#[derive(Hash, Eq, PartialEq)]
pub(super) enum Operation {
    Lookup {
        label: Option<String>,
        labels: Vec<String>,
        predicate: Option<PredicateKey>,
    },
    Expand(EndpointSide, Option<String>, Option<PredicateKey>),
}
impl Operation {
    pub(super) fn lookup(request: &NodeScanRequest) -> Self {
        Self::Lookup {
            label: request.label.clone(),
            labels: request.labels.clone(),
            predicate: request.options.predicate.as_ref().map(PredicateKey::from),
        }
    }

    pub(super) fn expand(side: EndpointSide, request: &LinkScanRequest) -> Self {
        Self::Expand(
            side,
            request.kind.clone(),
            request.options.predicate.as_ref().map(PredicateKey::from),
        )
    }
}
#[derive(Hash, Eq, PartialEq)]
struct Scope {
    operation: Operation,
    origin: Option<String>,
    args: Option<Vec<(String, Argument)>>,
}
#[derive(Hash, Eq, PartialEq)]
enum Key {
    Table(String),
    Id(Arc<Scope>, String),
}

pub struct DataCache {
    entries: LinkedHashMap<Key, GDSDataFrame>,
    capacity: usize,
    stats: CacheStats,
    provenance: bool,
}
impl Default for DataCache {
    fn default() -> Self {
        Self::new(false)
    }
}
impl DataCache {
    pub fn new(provenance: bool) -> Self {
        Self {
            entries: LinkedHashMap::new(),
            capacity: 10_000,
            stats: CacheStats::default(),
            provenance,
        }
    }
    pub fn provenance(&self) -> bool {
        self.provenance
    }
    pub fn stats(&self) -> CacheStats {
        self.stats
    }
    pub fn clear(&mut self) {
        self.entries.clear();
        self.stats.weight = 0;
    }
    pub(super) fn capture(&mut self) {
        self.clear();
        self.provenance = true;
    }
    pub fn set_capacity(&mut self, capacity: usize) {
        self.capacity = capacity;
        self.trim();
    }
    fn trim(&mut self) {
        while self.stats.weight > self.capacity {
            let (_, rows) = self.entries.pop_front().expect("positive cache weight");
            self.stats.weight -= rows.row_count().max(1);
            self.stats.evictions += 1;
        }
    }
    fn find(&mut self, key: &Key) -> Option<GDSDataFrame> {
        if let Some(rows) = self.entries.to_back(key) {
            self.stats.hits += 1;
            Some(rows.clone())
        } else {
            self.stats.misses += 1;
            None
        }
    }
    fn store(&mut self, key: Key, rows: GDSDataFrame) {
        let weight = rows.row_count().max(1);
        if weight > self.capacity {
            return;
        }
        if let Some(old) = self.entries.insert(key, rows) {
            self.stats.weight -= old.row_count().max(1);
        }
        self.stats.weight += weight;
        self.trim();
    }
    /// Authored arguments bypass whole-table reuse, including an empty map.
    pub fn get(
        &mut self,
        key: &str,
        load: impl FnOnce(bool) -> PolarsResult<GDSDataFrame>,
        has_args: bool,
    ) -> PolarsResult<GDSDataFrame> {
        if has_args || self.provenance || self.capacity == 0 {
            return load(self.provenance);
        }
        let key = Key::Table(key.to_owned());
        if let Some(rows) = self.find(&key) {
            return Ok(rows);
        }
        let rows = load(false)?;
        self.store(key, rows.clone());
        Ok(rows)
    }

    /// Only the live Path cursor uses keyed reads. The loader completes all
    /// pages, fallback and rechecks before any new entries become visible.
    pub(super) fn keyed(
        &mut self,
        operation: Operation,
        origin: Option<&str>,
        args: Option<&SourceArguments>,
        ids: &[String],
        cacheable: bool,
        load: impl FnOnce(&[String]) -> PolarsResult<GDSDataFrame>,
    ) -> PolarsResult<GDSDataFrame> {
        if !cacheable || self.provenance || self.capacity == 0 || ids.is_empty() {
            return load(ids);
        }
        let field = match &operation {
            Operation::Lookup { .. } => "id",
            Operation::Expand(side, ..) => side.column(),
        };
        let args = args.map(|map| {
            map.iter()
                .map(|(name, value)| (name.clone(), Argument::from(value)))
                .collect()
        });
        let scope = Arc::new(Scope {
            operation,
            origin: origin.map(str::to_owned),
            args,
        });
        // A pinned Node or a single anchor already has its own table.
        if let [id] = ids {
            let key = Key::Id(scope, id.clone());
            if let Some(rows) = self.find(&key) {
                return Ok(rows);
            }
            let rows = load(ids)?;
            self.store(key, rows.clone());
            return Ok(rows);
        }
        let mut seen = HashSet::new();
        let mut pending = Vec::new();
        let mut parts = Vec::new();
        for id in ids.iter().filter(|id| seen.insert(id.as_str())) {
            let key = Key::Id(scope.clone(), id.clone());
            let rows = self.find(&key);
            if rows.is_none() {
                pending.push(id.clone());
            }
            parts.push((id, rows.is_none(), rows));
        }
        if !pending.is_empty() {
            let rows = load(&pending)?;
            let mut groups = HashMap::<&str, Vec<IdxSize>>::new();
            for (i, id) in rows
                .dataframe()
                .column(field)?
                .str()?
                .into_iter()
                .enumerate()
            {
                if let Some(id) = id {
                    groups.entry(id).or_default().push(i as IdxSize);
                }
            }
            for (id, _, part) in &mut parts {
                if part.is_none() {
                    let indices = groups.remove(id.as_str()).unwrap_or_default();
                    *part = Some(
                        rows.dataframe()
                            .take(&IdxCa::from_vec("".into(), indices))?
                            .into(),
                    );
                }
            }
        }
        let mut result: Option<GDSDataFrame> = None;
        for (_, _, part) in &parts {
            let rows = part.as_ref().expect("resolved ID");
            if rows.row_count() == 0 {
                continue;
            }
            if let Some(out) = &mut result {
                out.vstack_in_place(rows)?;
            } else {
                result = Some(rows.clone())
            }
        }
        let result = result.unwrap_or_else(|| parts[0].2.clone().expect("empty result schema"));
        for (id, fetched, rows) in parts {
            if fetched {
                self.store(
                    Key::Id(scope.clone(), id.clone()),
                    rows.expect("completed read"),
                );
            }
        }
        Ok(result)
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
