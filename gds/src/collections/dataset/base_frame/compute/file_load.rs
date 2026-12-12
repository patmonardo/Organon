//! Local UTF-8 snapshots corresponding to FlowQuery Load.loadFromFile.
//! File reads require an explicit LOAD operation.
use super::super::{
    gql_expression::{self, ExpressionInputs},
    gql_ir::{FileFormat, FileUri},
    gql_match::MatchError,
    source_provider::{CancellationToken, SourceError, SourceResult, SourceValue},
};
use crate::collections::dataframe::{
    pl::{DataFrame, IdxCa, NamedFrom, Series},
    GDSDataFrame, GDSExpr, GDSLazyFrame,
};
use serde_json::Value;
use std::{collections::BTreeSet, fs};

/// Resolve once so the file read and its witness share the exact same URI.
pub(super) fn resolve(uri: &FileUri, inputs: ExpressionInputs<'_>) -> SourceResult<String> {
    match uri {
        FileUri::Literal(path) => Ok(path.clone()),
        FileUri::Template(parts) => template(parts, inputs),
        FileUri::Argument(name) => match inputs.args.and_then(|args| args.get(name)) {
            Some(SourceValue::String(path)) => Ok(path.clone()),
            Some(_) => Err(SourceError::Request(format!(
                "LOAD argument `{name}` must be a file:// URI string"
            ))),
            None => Err(SourceError::Request(format!(
                "missing statement argument `{name}` for LOAD"
            ))),
        },
    }
}

// Evaluate the entire template in one scalar projection. There is no LOAD
// row yet and no reason to read either graph provider to build the URI.
fn template(parts: &[GDSExpr], inputs: ExpressionInputs<'_>) -> SourceResult<String> {
    let mut expressions = Vec::with_capacity(parts.len());
    let variables = Default::default();
    for (index, part) in parts.iter().enumerate() {
        let expr = gql_expression::lower(
            part,
            |alias, property| {
                Err(MatchError::Invalid(format!(
                    "LOAD path cannot read row property {alias}.{property}"
                )))
            },
            &variables,
            inputs,
        )
        .map_err(|err| SourceError::Request(format!("LOAD path part {index}: {err}")))?;
        expressions.push(expr.alias(format!("part_{index}")));
    }
    let values = GDSDataFrame::new(DataFrame::new(1, vec![])?)
        .lazy()
        .select_exprs(expressions)
        .collect()?;
    let mut uri = String::new();
    for (index, column) in values.columns().iter().enumerate() {
        let text = column.str().ok().and_then(|s| s.get(0)).ok_or_else(|| {
            SourceError::Request(format!("LOAD path part {index} requires a non-null string"))
        })?;
        uri.push_str(text);
    }
    Ok(uri)
}

pub(super) fn read(
    uri: &str,
    format: FileFormat,
    fields: &BTreeSet<String>,
    signal: &CancellationToken,
) -> SourceResult<GDSDataFrame> {
    let value = decode(uri, format, signal)?;
    super::json_load::records(uri, &value, fields, signal)
}

fn decode(uri: &str, format: FileFormat, signal: &CancellationToken) -> SourceResult<Value> {
    signal.check()?;
    let path = uri
        .strip_prefix("file://")
        .filter(|path| !path.is_empty())
        .ok_or_else(|| {
            SourceError::Request(format!(
                "LOAD requires a nonempty file:// path, got '{uri}'"
            ))
        })?;
    let failed = |message: String| {
        SourceError::Response(format!("Failed to load data from {uri}. Error: {message}"))
    };
    if !fs::metadata(path)
        .map_err(|e| failed(e.to_string()))?
        .is_file()
    {
        return Err(failed("expected a regular file".into()));
    }
    let content = fs::read_to_string(path).map_err(|e| failed(e.to_string()))?;
    signal.check()?;
    let value = match format {
        FileFormat::Json => {
            let data: Value = serde_json::from_str(&content).map_err(|e| failed(e.to_string()))?;
            // Unlike Load.emit for LET, the file branch only emits arrays,
            // objects and strings. Numbers and booleans inside arrays survive.
            match data {
                Value::Bool(_) | Value::Number(_) => Value::Null,
                other => other,
            }
        }
        FileFormat::Text | FileFormat::Csv => Value::String(content),
    };
    signal.check()?;
    Ok(value)
}

/// Snapshot the input once. Taking parent positions preserves repeated visits
/// to the same file and avoids joining on possibly non-unique catalog keys.
pub(in crate::collections::dataset::base_frame) fn expand(
    input: GDSLazyFrame,
    parts: Vec<GDSExpr>,
    format: FileFormat,
    prefix: &str,
    fields: &BTreeSet<String>,
    signal: &CancellationToken,
    trace: bool,
) -> SourceResult<GDSLazyFrame> {
    signal.check()?;
    let count = parts.len();
    let expressions = parts
        .into_iter()
        .enumerate()
        .map(|(i, part)| part.alias(format!("__fq_part_{i}")))
        .collect();
    let input = input.with_columns_exprs(expressions).collect()?;
    let width = input.width() - count;
    let mut parents = Vec::new();
    let mut rows = Vec::new();
    let mut uris = Vec::new();
    let mut positions = Vec::new();
    for row in 0..input.height() {
        signal.check()?;
        let mut uri = String::new();
        for (index, part) in input.columns()[width..].iter().enumerate() {
            let text = part.str().ok().and_then(|s| s.get(row)).ok_or_else(|| {
                SourceError::Request(format!(
                    "LOAD row {row} path part {index} requires a non-null string"
                ))
            })?;
            uri.push_str(text);
        }
        let start = rows.len();
        match decode(&uri, format, signal)? {
            Value::Array(items) => rows.extend(items),
            Value::Null => {}
            item => rows.push(item),
        }
        for index in 0..rows.len() - start {
            parents.push(row as u32);
            if trace {
                uris.push(uri.clone());
                positions.push(index as u32);
            }
        }
    }
    signal.check()?;
    // Infer over every emitted record together, including sparse fields.
    let records = super::json_load::records(prefix, &Value::Array(rows), fields, signal)?;
    let parent = DataFrame::new(input.height(), input.columns()[..width].to_vec())?
        .take(&IdxCa::new("parent".into(), parents))?;
    let mut columns = parent.columns().to_vec();
    columns.extend(
        records
            .dataframe()
            .columns()
            .iter()
            .map(|c| c.clone().with_name(format!("{prefix}_{}", c.name()).into())),
    );
    if trace {
        columns.push(Series::new(format!("__fq_uri_{prefix}").into(), uris).into());
        columns.push(Series::new(format!("__fq_index_{prefix}").into(), positions).into());
    }
    Ok(GDSDataFrame::new(DataFrame::new(parent.height(), columns)?).lazy())
}
