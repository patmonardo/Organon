//! DirectCollect for the nine Oculus Components. A declaration comes from the
//! owning Rust driver. The only rows available here are the caller's input.
use super::dataframe::{self, identifier};
use crate::collections::dataframe::{pl::DataType, GDSDataFrame};
use crate::collections::dataset::core::{
    catalog::{frame_components, object_table},
    FrameSchema,
};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Program {
    table: Option<String>,
    field: Option<String>,
    input: Option<dataframe::Program>,
}

pub(super) fn collect(owner: &str, program: Program) -> Result<Value, String> {
    let Program {
        table,
        field,
        input,
    } = program;
    if table.iter().chain(&field).any(|s| !identifier(s)) {
        return Err("Invalid table or field name".into());
    }
    let component = frame_components()
        .find(|c| c.name == owner)
        .ok_or_else(|| format!("Unknown Component {owner}"))?;
    let tables: Vec<_> = component
        .tables()
        .filter(|(schema, _)| table.as_ref().is_none_or(|t| t == schema.name()))
        .filter(|(schema, _)| {
            field
                .as_ref()
                .is_none_or(|f| schema.columns().iter().any(|(k, _)| k == f))
        })
        .collect();
    if let Some(name) = &table {
        if tables.is_empty() {
            return Err(format!("No matching declaration for {owner}.{name}"));
        }
    }
    let mut result = json!({
        "type": "component", "frame": component.frame, "name": owner,
        "objectIndex": component.object_index,
        "tables": tables.iter().map(|(s, optional)| object_table(s, *optional)).collect::<Vec<_>>()
    });
    if let Some(input) = input {
        let name = table.ok_or("Inline data needs a Component table")?;
        let schema = tables[0].0;
        result["data"] = dataframe::collect_checked(input, |rows| check(schema, rows))
            .map_err(|e| format!("{owner}.{name}: {e}"))?;
    }
    Ok(result)
}

// The inline integer type is i64. Check unsigned columns in the declared
// domain before evaluation, retaining the safe integer representation on the wire.
fn check(schema: &FrameSchema, rows: &GDSDataFrame) -> Result<(), String> {
    let mut typed = rows.clone();
    for (name, ty) in schema.columns() {
        if *ty == DataType::UInt64 {
            let values = rows.get_column(name).map_err(|e| e.to_string())?;
            if values.dtype() != &DataType::Int64 {
                return Err(format!("Expected an integer for {name}"));
            }
            let unsigned = values.strict_cast(ty).map_err(|e| e.to_string())?;
            typed
                .dataframe_mut()
                .replace(name, unsigned.into())
                .map_err(|e| e.to_string())?;
        }
    }
    schema.check(&typed)
}
