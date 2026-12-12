//! FQ graph/bindings.ts: LET values and refreshable statement-backed bindings.
//! Adapted from Microsoft FlowQuery; MIT notice: ../node/FLOWQUERY-LICENSE.
//! Caller-owned, not a process singleton. Materialized query rows retain their
//! Polars representation; ordinary JSON values retain their JSON shape.

use super::{
    compute::{Provenance, Runner},
    source_context::SourceContext,
    source_provider::{CancellationToken, SourceError, SourceResult},
    statement::Statement,
};
use crate::collections::dataframe::GDSDataFrame;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    time::{Duration, Instant},
};

/// Resolved record snapshots passed to the Polars lowerer, not a second store.
pub type BindingFrames = BTreeMap<String, GDSDataFrame>;

#[derive(Debug, Clone)]
pub enum BindingValue {
    Json(Value),
    Records(GDSDataFrame),
}
impl From<Value> for BindingValue {
    fn from(value: Value) -> Self {
        Self::Json(value)
    }
}
impl From<GDSDataFrame> for BindingValue {
    fn from(records: GDSDataFrame) -> Self {
        Self::Records(records)
    }
}
impl BindingValue {
    pub fn json(&self) -> Option<&Value> {
        match self {
            Self::Json(value) => Some(value),
            _ => None,
        }
    }
    pub fn records(&self) -> Option<&GDSDataFrame> {
        match self {
            Self::Records(records) => Some(records),
            _ => None,
        }
    }
}
#[derive(Clone, Default)]
pub struct BindingEntry {
    pub provenance: Provenance,
    pub value: Option<BindingValue>,
    pub statement: Option<Statement>,
    pub is_refreshable: bool,
    pub refresh_every_ms: Option<u64>,
    pub cached_at: Option<Instant>,
    pub primed: bool,
}
#[derive(Clone, Default)]
pub struct Bindings {
    entries: BTreeMap<String, BindingEntry>,
    materializing: BTreeSet<String>,
}
impl Bindings {
    pub fn set(
        &mut self,
        name: impl Into<String>,
        value: impl Into<BindingValue>,
    ) -> SourceResult<()> {
        let name = name.into();
        if self.is_refreshable(&name) {
            return Err(SourceError::Request(format!(
                "Binding '{name}' is refreshable; drop it first"
            )));
        }
        self.entries.insert(
            name,
            BindingEntry {
                value: Some(value.into()),
                cached_at: Some(Instant::now()),
                primed: true,
                ..BindingEntry::default()
            },
        );
        Ok(())
    }
    pub fn get(&self, name: &str) -> Option<&BindingValue> {
        self.entries.get(name)?.value.as_ref()
    }
    pub fn has(&self, name: &str) -> bool {
        self.entries.contains_key(name)
    }
    pub fn delete(&mut self, name: &str) -> Option<BindingEntry> {
        self.entries.remove(name)
    }
    pub fn clear(&mut self) {
        self.entries.clear();
    }
    pub fn get_entry(&self, name: &str) -> Option<&BindingEntry> {
        self.entries.get(name)
    }
    pub fn is_refreshable(&self, name: &str) -> bool {
        self.entries
            .get(name)
            .is_some_and(|entry| entry.is_refreshable)
    }
    /// As in FQ, the caller eagerly evaluates the initial value at LET time.
    pub fn register_refreshable(
        &mut self,
        name: impl Into<String>,
        value: impl Into<BindingValue>,
        statement: Statement,
        refresh_every_ms: u64,
    ) -> SourceResult<()> {
        let name = name.into();
        if self.has(&name) {
            return Err(SourceError::Request(format!(
                "Binding '{name}' already exists; drop it first"
            )));
        }
        self.entries.insert(
            name,
            BindingEntry {
                value: Some(value.into()),
                provenance: Vec::new(),
                statement: Some(statement),
                is_refreshable: true,
                refresh_every_ms: Some(refresh_every_ms),
                cached_at: Some(Instant::now()),
                primed: true,
            },
        );
        Ok(())
    }
    pub(super) fn set_provenance(&mut self, name: &str, provenance: Provenance) {
        self.entries
            .get_mut(name)
            .expect("just registered")
            .provenance = provenance;
    }
    pub fn invalidate(&mut self, name: &str) {
        if let Some(entry) = self.entries.get_mut(name) {
            if entry.is_refreshable {
                entry.value = None;
                entry.provenance.clear();
                entry.primed = false;
                entry.cached_at = None;
            }
        }
    }
    /// Refresh on explicit materialize; get alone does not run a statement.
    /// Refresh captures the producing rows alongside the replacement records.
    pub fn materialize(&mut self, name: &str) -> SourceResult<()> {
        self.materialize_with_signal(name, None)
    }
    pub fn materialize_with_signal(
        &mut self,
        name: &str,
        signal: Option<&CancellationToken>,
    ) -> SourceResult<()> {
        let mut scope = signal
            .map(SourceContext::for_run)
            .unwrap_or_default()
            .with_bindings(self);
        let result = scope.context.materialize_binding(name);
        let closed = scope.context.close();
        result.and(closed)
    }
}

impl SourceContext {
    /// Nested LOAD uses the same cache and cycle guard as the calling query.
    pub(super) fn materialize_binding(&mut self, name: &str) -> SourceResult<()> {
        self.signal().check()?;
        let Some(entry) = self.bindings.entries.get(name) else {
            return Ok(());
        };
        if !entry.is_refreshable {
            return Ok(());
        }
        let Some(statement) = entry.statement.clone() else {
            return Ok(());
        };
        let fresh = entry.primed
            && match (entry.cached_at, entry.refresh_every_ms) {
                (Some(at), Some(ms)) => at.elapsed() < Duration::from_millis(ms),
                _ => false,
            };
        if fresh {
            return Ok(());
        }
        if !self.bindings.materializing.insert(name.to_owned()) {
            return Err(SourceError::Request(format!(
                "Cyclic refreshable binding dependency while materialising '{name}'"
            )));
        }
        let result = self.capture_binding(|context| Runner::run_nested(&statement, None, context));
        self.bindings.materializing.remove(name);
        let (records, provenance) = result?;
        let entry = self
            .bindings
            .entries
            .get_mut(name)
            .expect("synchronous statement retains its entry");
        entry.provenance = provenance;
        entry.value = Some(BindingValue::Records(records));
        entry.primed = true;
        entry.cached_at = Some(Instant::now());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::pl::{DataFrame, NamedFrom, Series};
    use crate::collections::dataset::base_frame::{
        gql_ir::{AstNode, NodePattern, Property, ReturnItem},
        graph_source::{GraphSources, LinkSource, NodeSource},
    };
    use serde_json::json;
    fn statement(fails: bool) -> Statement {
        let nodes = GDSDataFrame::new(
            DataFrame::new(2, vec![Series::new("id".into(), ["a", "b"]).into()]).unwrap(),
        );
        let links = GDSDataFrame::new(
            DataFrame::new(
                0,
                ["id", "source", "target"]
                    .iter()
                    .map(|name| Series::new((*name).into(), Vec::<String>::new()).into())
                    .collect(),
            )
            .unwrap(),
        );
        let mut input = AstNode::Match {
            start: NodePattern::new("n", None),
            links: Vec::new(),
        };
        if fails {
            input = AstNode::ArgumentEquals {
                input: Box::new(input),
                property: Property {
                    variable: "n".into(),
                    name: "id".into(),
                },
                argument: "required".into(),
            };
        }
        Statement::new(
            AstNode::Return {
                input: Box::new(input),
                columns: vec![ReturnItem {
                    property: Property {
                        variable: "n".into(),
                        name: "id".into(),
                    },
                    alias: "id".into(),
                }],
            },
            GraphSources::new(
                NodeSource::from_lazy(nodes.lazy()).unwrap(),
                LinkSource::from_lazy(links.lazy()).unwrap(),
            ),
        )
    }
    #[test]
    fn plain_values_preserve_json_shapes_and_distinguish_null_from_absence() {
        let mut bindings = Bindings::default();
        assert!(!bindings.has("v"));
        assert!(bindings.get("v").is_none());
        for value in [json!(null), json!(7), json!([1, 2]), json!({"name":"Ada"})] {
            bindings.set("v", value.clone()).unwrap();
            assert_eq!(bindings.get("v").unwrap().json(), Some(&value));
            assert!(bindings.get_entry("v").unwrap().primed);
            assert!(!bindings.is_refreshable("v"));
        }
        bindings.invalidate("v");
        bindings.materialize("v").unwrap();
        assert!(bindings.get("v").is_some());
        bindings.delete("v");
        assert!(!bindings.has("v"));
        bindings.materialize("missing").unwrap();
        bindings.set("v", json!(true)).unwrap();
        bindings.clear();
        assert!(!bindings.has("v"));
    }
    #[test]
    fn refreshable_values_require_explicit_drop_before_replacement() {
        let mut bindings = Bindings::default();
        bindings.set("v", json!(1)).unwrap();
        assert!(bindings
            .register_refreshable("v", json!([]), statement(false), 0)
            .is_err());
        bindings.delete("v");
        bindings
            .register_refreshable("v", json!([]), statement(false), 100_000)
            .unwrap();
        assert!(bindings.set("v", json!(2)).is_err());
        assert!(bindings
            .register_refreshable("v", json!([]), statement(false), 0)
            .is_err());
        bindings.materialize("v").unwrap();
        assert_eq!(bindings.get("v").unwrap().json(), Some(&json!([])));
        bindings.invalidate("v");
        assert!(bindings.has("v"));
        assert!(bindings.get("v").is_none());
        assert!(!bindings.get_entry("v").unwrap().primed);
        bindings.materialize("v").unwrap();
        assert_eq!(bindings.get("v").unwrap().records().unwrap().row_count(), 2);
        assert!(bindings.get_entry("v").unwrap().primed);
        bindings.delete("v");
        bindings.set("v", json!(3)).unwrap();
    }
    #[test]
    fn expired_binding_refreshes_from_the_same_internal_ast_and_keeps_polars_records() {
        let mut bindings = Bindings::default();
        bindings
            .register_refreshable("v", json!([{"id":"old"}]), statement(false), 0)
            .unwrap();
        bindings.materialize("v").unwrap();
        let rows = bindings.get("v").unwrap().records().unwrap();
        assert_eq!(
            rows.get_column("id").unwrap().str().unwrap().get(0),
            Some("a")
        );
        assert_eq!(rows.row_count(), 2);
    }
    #[test]
    fn failed_refresh_preserves_the_last_good_value_and_clears_the_refresh_guard() {
        let mut bindings = Bindings::default();
        bindings
            .register_refreshable("v", json!(["last good"]), statement(true), 0)
            .unwrap();
        for _ in 0..2 {
            assert!(bindings
                .materialize("v")
                .unwrap_err()
                .to_string()
                .contains("missing statement argument"));
        }
        assert_eq!(
            bindings.get("v").unwrap().json(),
            Some(&json!(["last good"]))
        );
        bindings.invalidate("v");
        assert!(bindings.materialize("v").is_err());
        assert!(bindings.get("v").is_none());
    }
}
