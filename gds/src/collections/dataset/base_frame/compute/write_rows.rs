//! Expand changes against one materialized record binding per operation.
use super::super::{
    gql_ir::BindingKind,
    source_context::SourceContext,
    source_provider::{SourceError, SourceResult},
    statement::Statement,
    write_set::{check_change, FrameTransaction, PropertyOrigin},
};
use super::{
    provenance::trace_cell, CellTrace, PropertyWriteTrace, RowProvenance, RunnerMetadata,
    RuntimeBinding, WriteTrace,
};
use crate::collections::dataframe::{
    pl::{AnyValue, Series},
    GDSDataFrame,
};
use serde_json::{Number, Value};
use std::{collections::BTreeMap, sync::Arc};

/// Origin of a committed change. Zero-based operation positions include LET and DROP.
#[derive(Clone)]
pub struct WriteProvenance {
    pub operation: usize,
    /// Absent for a direct Write.
    pub input: Option<WriteInput>,
}

/// A snapshot of the producing binding before any later replacement.
#[derive(Clone)]
pub struct WriteInput {
    pub binding: Arc<str>,
    /// Zero-based position in the materialized binding.
    pub row: usize,
    /// Caller-supplied records may have no captured query.
    pub source: Option<Arc<RowProvenance>>,
    fields: Arc<BTreeMap<String, Series>>,
}

impl WriteInput {
    /// Projected column supplying a JSON pointer such as /properties/form.
    pub fn column(&self, pointer: &str) -> Option<&str> {
        self.fields.get(pointer).map(|s| s.name().as_str())
    }

    /// Follow a projected field into the producing query. Literal fields
    /// and records without captured lineage have no upstream cell trace.
    pub fn trace_field(&self, pointer: &str) -> SourceResult<Option<CellTrace<'_>>> {
        let (Some(field), Some(source)) = (self.fields.get(pointer), self.source.as_deref()) else {
            return Ok(None);
        };
        let name = field.name().as_str();
        let Some(lineage) = source.columns.get(name) else {
            return Ok(None);
        };
        trace_cell(name, field.slice(self.row as i64, 1), lineage, Some(source)).map(Some)
    }
}

pub(super) fn stage(
    context: &mut SourceContext,
    tx: &mut FrameTransaction<'_>,
    name: &str,
    template: &Value,
    operation: usize,
    origins: &mut Vec<WriteProvenance>,
) -> SourceResult<()> {
    check_change(template)?;
    context.materialize_binding(name)?;
    let entry = context
        .bindings
        .get_entry(name)
        .filter(|entry| entry.value.is_some())
        .ok_or_else(|| SourceError::Request(format!("Binding '{name}' is not defined")))?;
    let records = entry
        .value
        .as_ref()
        .and_then(|value| value.records())
        .ok_or_else(|| {
            SourceError::Request(format!(
                "Row-driven writes require a record binding for '{name}'"
            ))
        })?;
    let mut slots = Vec::new();
    columns(template, "", records, &mut slots)?;
    // Share the projected Series across changes, retaining only referenced columns.
    let snapshot = context.capture.then(|| {
        (
            Arc::<str>::from(name),
            Arc::new(slots.iter().cloned().collect::<BTreeMap<_, _>>()),
        )
    });
    let signal = context.signal();
    for row in 0..records.row_count() {
        signal.check()?;
        let mut change = template.clone();
        for (pointer, column) in &slots {
            let value = scalar(column.get(row)?).ok_or_else(|| {
                SourceError::Unsupported(format!(
                    "Expected a finite scalar in '{name}.{}' at row {row}",
                    column.name()
                ))
            })?;
            *change
                .pointer_mut(pointer)
                .expect("disjoint template leaves") = value;
        }
        tx.add_program_change(change)?;
        if let Some((binding, fields)) = &snapshot {
            origins.push(WriteProvenance {
                operation,
                input: Some(WriteInput {
                    binding: binding.clone(),
                    row,
                    source: entry.provenance.get(row).cloned(),
                    fields: fields.clone(),
                }),
            });
        }
    }
    Ok(())
}

// Resolve fields once, including for empty inputs. JSON pointers only address
// the authored template, so a cell can never introduce another substitution.
fn columns(
    value: &Value,
    path: &str,
    records: &GDSDataFrame,
    slots: &mut Vec<(String, Series)>,
) -> SourceResult<()> {
    match value {
        Value::Object(map) if map.len() == 1 && map.contains_key("$column") => {
            let name = map["$column"]
                .as_str()
                .ok_or_else(|| SourceError::Request(format!("Expected a column name at {path}")))?;
            slots.push((path.into(), records.get_column(name)?));
        }
        Value::Object(map) => {
            for (key, field) in map {
                let key = key.replace('~', "~0").replace('/', "~1");
                columns(field, &format!("{path}/{key}"), records, slots)?;
            }
        }
        Value::Array(items) => {
            for (index, field) in items.iter().enumerate() {
                columns(field, &format!("{path}/{index}"), records, slots)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn scalar(value: AnyValue<'_>) -> Option<Value> {
    Some(match value {
        AnyValue::Null => Value::Null,
        AnyValue::Boolean(v) => v.into(),
        AnyValue::String(v) => v.into(),
        AnyValue::StringOwned(v) => v.as_str().into(),
        AnyValue::Int8(v) => v.into(),
        AnyValue::Int16(v) => v.into(),
        AnyValue::Int32(v) => v.into(),
        AnyValue::Int64(v) => v.into(),
        AnyValue::UInt8(v) => v.into(),
        AnyValue::UInt16(v) => v.into(),
        AnyValue::UInt32(v) => v.into(),
        AnyValue::UInt64(v) => v.into(),
        AnyValue::Float32(v) => Number::from_f64(v.into())?.into(),
        AnyValue::Float64(v) => Number::from_f64(v)?.into(),
        _ => return None,
    })
}

/// Keep only last writers of properties referenced by this LET. The graph
/// itself stays in the scheduled Statement. Multiple fields can share a change.
#[derive(Default)]
pub(in crate::collections::dataset::base_frame) struct WriteSnapshot {
    properties: BTreeMap<BindingKind, BTreeMap<String, BTreeMap<String, PropertyOrigin>>>,
    changes: BTreeMap<usize, (Value, WriteProvenance)>,
}

impl WriteSnapshot {
    pub(super) fn capture(
        query: &Statement,
        tx: &FrameTransaction<'_>,
        origins: &[WriteProvenance],
    ) -> Option<Arc<Self>> {
        let (targets, changes) = tx.captured_writes()?;
        if targets.is_empty() {
            return None;
        }
        let mut metadata = RunnerMetadata::default();
        metadata.inspect(query.ast());
        let mut snapshot = Self::default();
        for (kind, elements) in targets {
            if !query.reads_local(*kind) {
                continue;
            }
            let fields = metadata
                .info
                .returns
                .values()
                .flat_map(|column| &column.references)
                .filter(|reference| reference.kind == *kind && reference.entity.is_none())
                .map(|reference| reference.property.as_str())
                .collect::<std::collections::BTreeSet<_>>();
            if fields.is_empty() {
                continue;
            }
            for (id, history) in elements {
                for (name, origin) in &history.properties {
                    if !fields.contains(name.as_str()) {
                        continue;
                    }
                    snapshot
                        .properties
                        .entry(*kind)
                        .or_default()
                        .entry(id.clone())
                        .or_default()
                        .insert(name.clone(), *origin);
                    snapshot.changes.entry(origin.index).or_insert_with(|| {
                        (changes[origin.index].clone(), origins[origin.index].clone())
                    });
                }
            }
        }
        (!snapshot.changes.is_empty()).then(|| Arc::new(snapshot))
    }

    pub(super) fn writer<'a>(
        &'a self,
        binding: &'a RuntimeBinding,
        property: &str,
    ) -> Option<PropertyWriteTrace<'a>> {
        let id = binding.id.as_deref()?;
        let origin = self.properties.get(&binding.kind)?.get(id)?.get(property)?;
        let (change, provenance) = self.changes.get(&origin.index)?;
        Some(PropertyWriteTrace::new(
            WriteTrace {
                id,
                index: origin.index,
                action: origin.action,
                change,
                origin: provenance,
            },
            origin,
            property,
        ))
    }
}
