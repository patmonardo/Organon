//! FlowQuery arithmetic requires numbers. A null operand can make even
//! a nonnumeric partner irrelevant, so check presence on the selected rows.
use super::{
    Arc, BaseColumnUdf, Builtin, Column, DataType, Field, IntoColumn, LazyLock, PolarsError,
    PolarsResult, Schema,
};
use polars::prelude::{arity::broadcast_try_binary_elementwise, Float64Chunked};

#[derive(Clone, Copy)]
enum Operation {
    Input,
    Power,
    Round,
}

pub(crate) static MATH_INPUT: LazyLock<Builtin> =
    LazyLock::new(|| builtin("organon.flow.math_input.v1", Operation::Input, true));
pub(crate) static POWER: LazyLock<Builtin> =
    LazyLock::new(|| builtin("organon.flow.pow.v1", Operation::Power, true));
pub(crate) static ROUND_TO: LazyLock<Builtin> =
    LazyLock::new(|| builtin("organon.round_to.v1", Operation::Round, true));

// Probes only determine which rows enter a later CASE or coalesce arm.
pub(super) static INPUT_PROBE: LazyLock<Builtin> =
    LazyLock::new(|| builtin("organon.flow.math_input_probe.v1", Operation::Input, false));
pub(super) static POWER_PROBE: LazyLock<Builtin> =
    LazyLock::new(|| builtin("organon.flow.pow_probe.v1", Operation::Power, false));
pub(super) static ROUND_PROBE: LazyLock<Builtin> =
    LazyLock::new(|| builtin("organon.round_to_probe.v1", Operation::Round, false));

fn builtin(name: &'static str, op: Operation, strict: bool) -> Builtin {
    Builtin {
        name,
        arity: if matches!(op, Operation::Input) { 1 } else { 2 },
        implementation: Arc::new(BaseColumnUdf::new(
            move |columns: &mut [Column]| evaluate(columns, op, strict),
            |_: &Schema, fields: &[Field]| {
                Ok(Field::new(fields[0].name().clone(), DataType::Float64))
            },
        )),
    }
}

fn evaluate(columns: &[Column], op: Operation, strict: bool) -> PolarsResult<Column> {
    let first = &columns[0];
    if matches!(op, Operation::Input) {
        if first.dtype().is_primitive_numeric() {
            return first.strict_cast(&DataType::Float64);
        }
        if strict && first.null_count() != first.len() {
            return Err(PolarsError::InvalidOperation(
                format!("expected a numeric operand, got {}", first.dtype()).into(),
            ));
        }
        return Ok(Column::full_null(
            first.name().clone(),
            first.len(),
            &DataType::Float64,
        ));
    }

    let second = &columns[1];
    if !first.dtype().is_primitive_numeric() || !second.dtype().is_primitive_numeric() {
        // pow checks for either null first. round validates its value before
        // considering precision, but skips precision for a missing value.
        let nulls: Float64Chunked = broadcast_try_binary_elementwise(
            &first.is_not_null(),
            &second.is_not_null(),
            |x, y| -> PolarsResult<Option<f64>> {
                if strict && x == Some(true) {
                    if matches!(op, Operation::Round) && !first.dtype().is_primitive_numeric() {
                        return Err(PolarsError::InvalidOperation(
                            "round expects a numeric value".into(),
                        ));
                    }
                    if y == Some(true) {
                        let message = match op {
                            Operation::Power => "pow expects a numeric base and exponent",
                            _ => "round expects numeric precision",
                        };
                        return Err(PolarsError::InvalidOperation(message.into()));
                    }
                }
                Ok(None)
            },
        )?;
        return Ok(nulls.into_column());
    }

    let value = first.strict_cast(&DataType::Float64)?;
    let argument = second.strict_cast(&DataType::Float64)?;
    let output: Float64Chunked = broadcast_try_binary_elementwise(
        value.f64()?,
        argument.f64()?,
        |x, y| -> PolarsResult<Option<f64>> {
            let (Some(x), Some(y)) = (x, y) else {
                return Ok(None);
            };
            match op {
                Operation::Power => {
                    // ECMAScript differs from powf for ±1 with nonfinite
                    // exponents. Avoid rewriting pow(-Infinity, 0.5) to sqrt.
                    Ok(Some(if x.abs() == 1.0 && !y.is_finite() {
                        f64::NAN
                    } else {
                        x.powf(y)
                    }))
                }
                Operation::Round => {
                    if !y.is_finite() || y.fract() != 0.0 {
                        return if strict {
                            Err(PolarsError::InvalidOperation(
                                "round precision must be a finite integer".into(),
                            ))
                        } else {
                            Ok(None)
                        };
                    }
                    let factor = 10.0f64.powf(y);
                    Ok(Some((x * factor).round() / factor))
                }
                Operation::Input => unreachable!(),
            }
        },
    )?;
    Ok(output.into_column())
}

// Polars % uses floor division. FlowQuery uses the sign of the dividend.
// Input validation and null handling are shared with the other math helpers.
pub(crate) static REMAINDER: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.flow.remainder.v1",
    arity: 2,
    implementation: Arc::new(BaseColumnUdf::new(
        |columns: &mut [Column]| {
            use polars::prelude::arity::broadcast_binary_elementwise_values;
            super::broadcast_len(columns)?;
            let result: Float64Chunked = broadcast_binary_elementwise_values(
                columns[0].f64()?,
                columns[1].f64()?,
                |a, b| a % b,
            );
            Ok(result.into_column())
        },
        |_: &Schema, fields: &[Field]| Ok(Field::new(fields[0].name().clone(), DataType::Float64)),
    )),
});
