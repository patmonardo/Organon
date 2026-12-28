//! Collect one bounded, inline DataFrame. The request cannot name a file or
//! change the Dataset catalog. Lower only the declared DF expression vocabulary.
use crate::collections::dataframe::{
    functions::{col_exact, lit},
    pl::{AnyValue, Column, DataType, Expr, NamedFrom, Series},
    prelude::{SortOptions, WindowMapping},
    GDSDataFrame,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Program {
    columns: Vec<InputColumn>,
    steps: Vec<Step>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct InputColumn {
    name: String,
    #[serde(flatten)]
    data: Values,
}

#[derive(Deserialize)]
#[serde(tag = "dtype", content = "values", rename_all = "lowercase")]
enum Values {
    I64(Vec<Option<i64>>),
    F64(Vec<Option<f64>>),
    Str(Vec<Option<String>>),
    Bool(Vec<Option<bool>>),
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase", deny_unknown_fields)]
enum Step {
    Filter { predicate: Expression },
    Select { expressions: Vec<Projection> },
}

// Keep windows local to select. Filters and MetaFrame calculations share
// the original scalar Expression contract.
#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum Projection {
    Scalar(Expression),
    Window {
        input: Expression,
        window: Window,
        alias: Option<String>,
    },
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase", deny_unknown_fields)]
enum Window {
    Mean {
        by: String,
    },
    Count {
        by: String,
    },
    Shift {
        by: String,
        order: String,
        periods: i64,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Expression {
    column: String,
    ops: Vec<Operation>,
    pub(super) alias: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Operation {
    op: String,
    value: Value,
}

pub(super) fn identifier(name: &str) -> bool {
    !name.is_empty()
        && name != "__proto__"
        && name.len() <= 64
        && !name.starts_with(|c: char| c.is_ascii_digit())
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

impl InputColumn {
    fn build(self) -> Result<Column, String> {
        let name = self.name.into();
        let series = match self.data {
            Values::I64(xs) => {
                if xs
                    .iter()
                    .flatten()
                    .any(|x| x.unsigned_abs() > 9_007_199_254_740_991)
                {
                    return Err("i64 exceeds the TSJSON safe integer range".into());
                }
                Series::new(name, xs)
            }
            Values::F64(xs) => Series::new(name, xs),
            Values::Str(xs) => {
                if xs.iter().flatten().any(|s| s.encode_utf16().count() > 256) {
                    return Err("String exceeds 256 characters".into());
                }
                Series::new(name, xs)
            }
            Values::Bool(xs) => Series::new(name, xs),
        };
        Ok(series.into())
    }
}

type Fields = HashMap<String, DataType>;

impl Projection {
    fn lower(self, fields: &Fields) -> Result<(String, Expr, DataType), String> {
        let (input, window, alias) = match self {
            Self::Scalar(mut expr) => {
                let alias = expr.alias.take();
                (expr, None, alias)
            }
            Self::Window {
                input,
                window,
                alias,
            } => {
                if input.alias.is_some() {
                    return Err("Alias the window result instead of its input".into());
                }
                (input, Some(window), alias)
            }
        };
        let (expr, dtype) = input.lower(fields)?;
        let name = alias.unwrap_or(input.column);
        let key = |column: &str| {
            if !fields.contains_key(column) {
                return Err(format!("Unknown window column '{column}'"));
            }
            Ok(col_exact(column))
        };
        let (expr, dtype) = match window {
            None => (expr, dtype),
            Some(Window::Mean { by }) => {
                if !matches!(dtype, DataType::Int64 | DataType::Float64) {
                    return Err("Window mean requires numeric input".into());
                }
                (
                    expr.mean().over([key(&by)?]).map_err(|e| e.to_string())?,
                    DataType::Float64,
                )
            }
            Some(Window::Count { by }) => (
                expr.count()
                    .over([key(&by)?])
                    .map_err(|e| e.to_string())?
                    .cast(DataType::Int64),
                DataType::Int64,
            ),
            Some(Window::Shift { by, order, periods }) => {
                if !(-1000..=1000).contains(&periods) {
                    return Err("Window shift must be between -1000 and 1000".into());
                }
                let shifted = expr
                    .shift(lit(periods))
                    .over_with_options(
                        Some([key(&by)?]),
                        Some(([key(&order)?], SortOptions::default())),
                        WindowMapping::GroupsToRows,
                    )
                    .map_err(|e| e.to_string())?;
                (shifted, dtype)
            }
        };
        Ok((name, expr, dtype))
    }
}

impl Expression {
    pub(super) fn lower(&self, fields: &Fields) -> Result<(Expr, DataType), String> {
        let mut dtype = fields
            .get(&self.column)
            .cloned()
            .ok_or_else(|| format!("Unknown column '{}'", self.column))?;
        let mut expr = col_exact(&self.column);
        if self.ops.len() > 8 {
            return Err("At most 8 operators per expression".into());
        }
        for Operation { op, value } in &self.ops {
            let numeric = matches!(dtype, DataType::Float64 | DataType::Int64);
            let operand = match value {
                Value::Number(n) if numeric => lit(n.as_f64().ok_or("Expected a finite number")?),
                Value::Bool(b) if dtype == DataType::Boolean => lit(*b),
                Value::String(s)
                    if dtype == DataType::String && s.encode_utf16().count() <= 256 =>
                {
                    lit(s.clone())
                }
                _ => return Err(format!("Incompatible operand for '{}'", self.column)),
            };
            // Numeric DF expressions promote to f64. Unmodified i64 columns
            // retain their integer type throughout projection.
            if numeric {
                expr = expr.cast(DataType::Float64);
            }
            let mut result_type = DataType::Boolean;
            expr = match op.as_str() {
                "eq" => expr.eq(operand),
                "ne" => expr.neq(operand),
                "gt" if numeric => expr.gt(operand),
                "ge" if numeric => expr.gt_eq(operand),
                "lt" if numeric => expr.lt(operand),
                "le" if numeric => expr.lt_eq(operand),
                "add" | "sub" | "mul" | "div" if numeric => {
                    result_type = DataType::Float64;
                    match op.as_str() {
                        "add" => expr + operand,
                        "sub" => expr - operand,
                        "mul" => expr * operand,
                        _ if value.as_f64() == Some(0.0) => return Err("Division by zero".into()),
                        _ => expr / operand,
                    }
                }
                _ => return Err(format!("Invalid operator '{op}' for {dtype}")),
            };
            dtype = result_type;
        }
        Ok((expr, dtype))
    }
}

pub(super) fn inline_frame(inputs: Vec<InputColumn>) -> Result<GDSDataFrame, String> {
    if !(1..=32).contains(&inputs.len()) {
        return Err("Expected 1–32 columns".into());
    }
    let mut fields = Fields::new();
    let mut columns = Vec::new();
    for input in inputs {
        let name = input.name.clone();
        let column = input.build()?;
        if !identifier(&name) || fields.insert(name, column.dtype().clone()).is_some() {
            return Err("Invalid or duplicate column name".into());
        }
        if !(1..=1000).contains(&column.len()) {
            return Err("Expected 1–1000 input rows".into());
        }
        columns.push(column);
    }
    let frame = crate::collections::dataframe::pl::DataFrame::new_infer_height(columns)
        .map_err(|e| e.to_string())?;
    Ok(GDSDataFrame::new(frame))
}

pub(super) fn collect(program: Program) -> Result<Value, String> {
    collect_checked(program, |_| Ok(()))
}

pub(super) fn collect_checked(
    program: Program,
    check: impl FnOnce(&GDSDataFrame) -> Result<(), String>,
) -> Result<Value, String> {
    if program.steps.len() > 16 {
        return Err("Expected at most 16 steps".into());
    }
    let frame = inline_frame(program.columns)?;
    check(&frame)?;
    let mut fields: Fields = frame
        .dataframe()
        .columns()
        .iter()
        .map(|c| (c.name().to_string(), c.dtype().clone()))
        .collect();
    let mut lazy = frame.lazy();
    for step in program.steps {
        lazy = match step {
            Step::Filter { predicate } => {
                let (expr, dtype) = predicate.lower(&fields)?;
                if dtype != DataType::Boolean || predicate.alias.is_some() {
                    return Err("Filter requires an unaliased Boolean expression".into());
                }
                lazy.filter(expr)
            }
            Step::Select { expressions } => {
                if !(1..=32).contains(&expressions.len()) {
                    return Err("Select requires 1–32 columns".into());
                }
                let mut next = Fields::new();
                let mut projection = Vec::new();
                for expr in expressions {
                    let (name, value, dtype) = expr.lower(&fields)?;
                    if !identifier(&name) || next.insert(name.clone(), dtype).is_some() {
                        return Err("Invalid or duplicate projected name".into());
                    }
                    projection.push(value.alias(name.as_str()));
                }
                fields = next;
                lazy.select_exprs(projection)
            }
        };
    }
    let prepared = lazy.prepare().map_err(|e| e.to_string())?;
    let authored = prepared
        .lazyframe()
        .explain(false)
        .map_err(|e| e.to_string())?;
    let optimized = prepared
        .lazyframe()
        .explain(true)
        .map_err(|e| e.to_string())?;
    let result = prepared.collect_frame().map_err(|e| e.to_string())?;
    table(&result, authored, optimized)
}

pub(super) fn table(
    result: &GDSDataFrame,
    authored: String,
    optimized: String,
) -> Result<Value, String> {
    let df = result.dataframe();
    let mut profile = Vec::new();
    let mut rows = vec![serde_json::Map::new(); df.height()];
    for column in df.columns() {
        let name = column.name().as_str();
        profile.push(json!({
            "name": name, "dtype": column.dtype().to_string(), "nulls": column.null_count(),
            "distinct": column.n_unique().map_err(|e| e.to_string())?,
        }));
        for (i, row) in rows.iter_mut().enumerate() {
            let value = match column.get(i).map_err(|e| e.to_string())? {
                AnyValue::Int64(v) => json!(v),
                AnyValue::Float64(v) if v.is_finite() => json!(v),
                AnyValue::Boolean(v) => json!(v),
                AnyValue::String(v) => json!(v),
                AnyValue::StringOwned(v) => json!(v.as_str()),
                AnyValue::Null => Value::Null,
                _ => return Err(format!("Non-finite or unsupported result in '{name}'")),
            };
            row.insert(name.into(), value);
        }
    }
    Ok(json!({"columns":profile, "rows":rows, "plan":{"authored":authored,"optimized":optimized}}))
}
