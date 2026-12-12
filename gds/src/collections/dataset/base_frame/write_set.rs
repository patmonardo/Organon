//! Query-scoped changes from FlowQuery's `graph/write_set.ts`.
//!
//! Layer: Kernel. Target: conceptual validity and empirical adequacy.
//! Ordered changes, explicit routing and backend outcomes keep the operation
//! inspectable (reflexive consistency); pending batches and resolved references
//! mediate between query operations and a backend. Tests check those invariants.
//!
//! `apply_to` executes a complete batch against an in-memory KnowledgeGraph's
//! Polars Frames. Runner::run_on uses begin_on to stage changes across reads.
//! Provider commit/rollback dispatch and durable storage remain separate work.
//! JSON represents the upstream dynamic values;
//! JS undefined, bigint, Date and callable values are outside this slice.
//!
//! Adapted from Microsoft FlowQuery; MIT notice: FLOWQUERY-LICENSE.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::source_provider::{SourceError, SourceResult};

pub const WRITE_CONTRACT_VERSION: u32 = 1;
/// FlowQuery's dynamic operation object. `add` checks the string `op` field;
/// the clause executor/backend is responsible for operation-specific fields.
pub type WriteChange = Value;
pub type WriteIds = BTreeMap<String, Value>;
pub type WriteStats = BTreeMap<String, f64>;

/// Shared identity of a backend function, corresponding to TS functionClass.
/// Clone the token for bindings of the same backend; names alone are not identity.
#[derive(Debug, Clone, Default)]
pub struct BackendFunction(Arc<()>);

#[derive(Debug, Clone)]
pub struct WriteBackend {
    pub name: String,
    pub function: BackendFunction,
    pub request_index: usize,
    pub args: Vec<Value>,
    pub graph: bool,
    pub graph_name: Option<String>,
}

/// Graph bindings sharing a backend function and arguments share a write set.
/// Graph names deliberately do not participate in backend identity.
pub fn same_backend(left: &WriteBackend, right: &WriteBackend) -> bool {
    Arc::ptr_eq(&left.function.0, &right.function.0)
        && left.graph == right.graph
        && canonical_key(&Value::Array(left.args.clone()))
            == canonical_key(&Value::Array(right.args.clone()))
}

/// Only the backend's IDs and counters, before the collector assembles a result.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WriteResponse {
    #[serde(default)]
    pub ids: WriteIds,
    #[serde(default)]
    pub stats: WriteStats,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WriteResult {
    pub ids: WriteIds,
    pub stats: WriteStats,
    pub changes: Vec<Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WriteRequest {
    pub version: u32,
    pub operation: WriteOperation,
    pub changes: Vec<WriteChange>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WriteOperation {
    Write,
}

impl WriteRequest {
    pub fn new(changes: Vec<WriteChange>) -> SourceResult<Self> {
        for change in &changes {
            check_change(change)?;
        }
        Ok(Self {
            version: WRITE_CONTRACT_VERSION,
            operation: WriteOperation::Write,
            changes,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransactionRequest {
    pub version: u32,
    pub operation: TransactionOperation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TransactionOperation {
    Commit,
    Rollback,
}

impl TransactionRequest {
    pub fn new(operation: TransactionOperation) -> Self {
        Self {
            version: WRITE_CONTRACT_VERSION,
            operation,
        }
    }
}

impl WriteBackend {
    pub fn description(&self) -> String {
        let args: Vec<_> = self
            .args
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != self.request_index)
            .map(|(_, value)| value.to_string())
            .collect();
        let function = if args.is_empty() {
            self.name.clone()
        } else {
            format!("{}({})", self.name, args.join(", "))
        };
        if !self.graph {
            return function;
        }
        match self.graph_name.as_deref() {
            Some(name) if name != "default" => format!("graph {name} ({function})"),
            _ => format!("default graph {function}"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct WriteRoute {
    pub backend: WriteBackend,
    pub transactions: bool,
    pub graph_name: Option<String>,
    pub endpoints: Option<[String; 2]>,
}

/// One query's ordered change log and its unsent batch. Like upstream, draining
/// pending changes does not mark them sent: the executor owns success/failure.
pub struct WriteSet {
    changes: Vec<WriteChange>,
    pending: Vec<WriteChange>,
    backend: Option<WriteBackend>,
    pub transactional: bool,
    pub per_row: bool,
    pub sent: bool,
    pub committed: bool,
    ids: WriteIds,
    stats: WriteStats,
    pub routes: BTreeMap<String, WriteRoute>,
    deleted: BTreeSet<(String, String)>,
    bindings: BTreeMap<String, Box<dyn FnOnce(Value) + Send>>,
    next: u64,
}

impl Default for WriteSet {
    fn default() -> Self {
        Self {
            changes: Vec::new(),
            pending: Vec::new(),
            backend: None,
            transactional: true,
            per_row: false,
            sent: false,
            committed: false,
            ids: WriteIds::new(),
            stats: WriteStats::new(),
            routes: BTreeMap::new(),
            deleted: BTreeSet::new(),
            bindings: BTreeMap::new(),
            next: 1,
        }
    }
}

impl WriteSet {
    pub fn changes(&self) -> &[WriteChange] {
        &self.changes
    }
    pub fn pending(&self) -> usize {
        self.pending.len()
    }
    pub fn backend(&self) -> Option<&WriteBackend> {
        self.backend.as_ref()
    }

    pub fn ids(&self) -> &WriteIds {
        &self.ids
    }
    pub fn stats(&self) -> &WriteStats {
        &self.stats
    }

    /// Pin the query to one backend, and accumulate transaction support.
    pub fn route(&mut self, route: WriteRoute) -> SourceResult<()> {
        if let Some(current) = &self.backend {
            if !same_backend(current, &route.backend) {
                return Err(SourceError::Request(format!(
                    "a query can only write through one backend function ({} and {})",
                    current.description(),
                    route.backend.description()
                )));
            }
        } else {
            self.backend = Some(route.backend);
        }
        self.transactional &= route.transactions;
        Ok(())
    }

    /// Return false for a repeated deletion in the same identity namespace.
    pub fn mark_deleted(&mut self, kind: impl Into<String>, target: &Value) -> bool {
        self.deleted.insert((kind.into(), canonical_key(target)))
    }

    pub fn new_ref(&mut self) -> String {
        let reference = format!("${}", self.next);
        self.next = self
            .next
            .checked_add(1)
            .expect("temporary reference space exhausted");
        reference
    }

    pub fn refs(&self) -> BTreeSet<String> {
        (1..self.next).map(|number| format!("${number}")).collect()
    }

    pub fn add(&mut self, change: WriteChange) -> SourceResult<()> {
        check_change(&change)?;
        self.pending.push(change.clone());
        self.changes.push(change);
        Ok(())
    }
    /// Drain the unsent batch, resolving IDs returned by preceding sends.
    /// The complete authored change log remains unchanged.
    pub fn take_pending(&mut self) -> Vec<WriteChange> {
        let refs = self.refs();
        let mut changes = std::mem::take(&mut self.pending);
        for change in &mut changes {
            replace_refs(change, &self.ids, &refs);
        }
        changes
    }

    pub fn bind(
        &mut self,
        reference: impl Into<String>,
        rebind: impl FnOnce(Value) + Send + 'static,
    ) {
        self.bindings.insert(reference.into(), Box::new(rebind));
    }

    /// Accumulate IDs and counters; run each registered rebinding at most once.
    pub fn absorb(&mut self, response: WriteResponse) {
        for (reference, id) in response.ids {
            self.ids.insert(reference.clone(), id.clone());
            if let Some(rebind) = self.bindings.remove(&reference) {
                rebind(id);
            }
        }
        for (key, value) in response.stats {
            *self.stats.entry(key).or_default() += value;
        }
    }

    /// Snapshot of the collected outcome, not evidence of commit or persistence.
    pub fn result(&self) -> WriteResult {
        WriteResult {
            ids: self.ids.clone(),
            stats: self.stats.clone(),
            changes: self.changes.clone(),
        }
    }
}

pub(super) fn check_change(change: &WriteChange) -> SourceResult<()> {
    if change
        .as_object()
        .and_then(|object| object.get("op"))
        .and_then(Value::as_str)
        .is_none()
    {
        return Err(SourceError::Request(
            "write change requires an object with a string op".into(),
        ));
    }
    Ok(())
}

/// Replace issued temporary refs recursively, leaving unknown strings and map
/// keys untouched. Like FQ, issued refs in property values are replaced too.
pub fn replace_refs(value: &mut Value, ids: &WriteIds, refs: &BTreeSet<String>) {
    match value {
        Value::String(reference) if refs.contains(reference) => {
            if let Some(id) = ids.get(reference) {
                *value = id.clone();
            }
        }
        Value::Array(values) => {
            for value in values {
                replace_refs(value, ids, refs);
            }
        }
        Value::Object(values) => {
            for value in values.values_mut() {
                replace_refs(value, ids, refs);
            }
        }
        _ => {}
    }
}

/// JSON subset of FQ's type-tagged canonicalKey. Object order is immaterial;
/// integral/floating spellings and negative zero share JS numeric identity.
fn canonical_key(value: &Value) -> String {
    match value {
        Value::Null => "z".to_string(),
        Value::Bool(value) => format!("b:{value}"),
        Value::Number(value) => {
            let number = value.as_f64().expect("JSON number");
            format!("n:{}", if number == 0.0 { 0.0 } else { number })
        }
        Value::String(value) => format!("s:{}", serde_json::to_string(value).expect("JSON string")),
        Value::Array(values) => format!(
            "[{}]",
            values
                .iter()
                .map(canonical_key)
                .collect::<Vec<_>>()
                .join(",")
        ),
        Value::Object(values) => {
            let mut keys: Vec<_> = values.keys().collect();
            keys.sort();
            format!(
                "{{{}}}",
                keys.into_iter()
                    .map(|key| format!(
                        "{}:{}",
                        serde_json::to_string(key).expect("JSON key"),
                        canonical_key(&values[key])
                    ))
                    .collect::<Vec<_>>()
                    .join(",")
            )
        }
    }
}

#[cfg(test)]
mod tests;

mod apply;
pub use apply::{FrameTransaction, WriteAction};
pub(super) use apply::{PropertyOrigin, TargetHistory, WriteTargets};
