//! Serializable temporal normalization for the Polars expression DSL.
use super::{
    Arc, BaseColumnUdf, Builtin, Column, DataType, Expr, Field, IntoColumn, LazyLock, PolarsError,
    PolarsResult, Schema,
};
use polars::prelude::{AnyValue, Series};

mod clock;
mod components;
mod duration;

// Decimal digits in a second, minute or hour, scaled to billionths.
fn decimal_nanos(digits: &str) -> Option<i64> {
    if !(1..=9).contains(&digits.len()) || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(digits.parse::<i64>().ok()? * 10i64.pow(9 - digits.len() as u32))
}

#[derive(Clone, Copy, PartialEq)]
enum Input {
    Legacy,
    Calendar,
    Clock,
}

// Normalize the different input types once. Calendar arithmetic and field
// extraction remain ordinary Polars datetime expressions.
pub(crate) static INSTANT: LazyLock<Builtin> =
    LazyLock::new(|| instant_builtin("organon.instant_millis.v2", Input::Calendar, true));
pub(crate) static CLOCK: LazyLock<Builtin> =
    LazyLock::new(|| instant_builtin("organon.clock_millis.v1", Input::Clock, true));
// Older plans have no component inputs or captured year.
pub(super) static LEGACY_INSTANT: LazyLock<Builtin> =
    LazyLock::new(|| instant_builtin("organon.instant_millis.v1", Input::Legacy, true));

// Polars evaluates branch masks over the whole batch. Only the copies
// used to determine which rows reach another branch tolerate bad values.
pub(super) static INSTANT_PROBE: LazyLock<Builtin> =
    LazyLock::new(|| instant_builtin("organon.instant_probe.v1", Input::Calendar, false));
pub(super) static CLOCK_PROBE: LazyLock<Builtin> =
    LazyLock::new(|| instant_builtin("organon.clock_probe.v1", Input::Clock, false));
pub(super) static DURATION_PROBE: LazyLock<Builtin> =
    LazyLock::new(|| duration_builtin("organon.duration_probe.v1", false));

pub(crate) fn is_temporal(expr: &Expr) -> bool {
    INSTANT.matches(expr) || CLOCK.matches(expr) || DURATION.matches(expr)
}

pub(crate) fn temporal_probe(expr: Expr) -> Expr {
    let Expr::AnonymousFunction { ref input, .. } = expr else {
        return expr;
    };
    if INSTANT.matches(&expr) {
        return INSTANT_PROBE.call(input.clone());
    }
    if CLOCK.matches(&expr) {
        return CLOCK_PROBE.call(input.clone());
    }
    if DURATION.matches(&expr) {
        return DURATION_PROBE.call(input.clone());
    }
    expr
}

fn instant_builtin(name: &'static str, kind: Input, strict: bool) -> Builtin {
    Builtin {
        name,
        arity: if kind == Input::Legacy { 1 } else { 2 },
        implementation: Arc::new(BaseColumnUdf::new(
            move |columns: &mut [Column]| instant(columns, kind, strict),
            |_: &Schema, fields: &[Field]| {
                Ok(Field::new(fields[0].name().clone(), instant_dtype()))
            },
        )),
    }
}

fn instant_dtype() -> DataType {
    use polars::prelude::{TimeUnit, TimeZone};
    DataType::Datetime(TimeUnit::Milliseconds, Some(TimeZone::UTC))
}

fn iso_millis(text: &str) -> Option<i64> {
    use chrono::{DateTime, NaiveDate, NaiveDateTime, NaiveTime};
    DateTime::parse_from_rfc3339(text)
        .map(|d| d.timestamp_millis())
        .or_else(|_| {
            text.parse::<NaiveDateTime>()
                .map(|d| d.and_utc().timestamp_millis())
        })
        .or_else(|_| {
            text.parse::<NaiveDate>()
                .map(|d| d.and_time(NaiveTime::MIN).and_utc().timestamp_millis())
        })
        .ok()
}

fn instant(columns: &mut [Column], kind: Input, strict: bool) -> PolarsResult<Column> {
    use chrono::DateTime;
    use polars::prelude::{arity::try_unary_elementwise, Int64Chunked};
    let input = &columns[0];
    let dtype = instant_dtype();
    match input.dtype() {
        DataType::String if kind != Input::Clock => {
            let epoch: Int64Chunked = try_unary_elementwise(input.str()?, |text| {
                let Some(s) = text else { return Ok(None) };
                match iso_millis(s) {
                    None if strict => Err(PolarsError::ComputeError(
                        format!("invalid ISO date or datetime: {s}").into(),
                    )),
                    value => Ok(value),
                }
            })?;
            epoch.into_column().strict_cast(&dtype)
        }
        DataType::Time if kind != Input::Clock => Err(PolarsError::InvalidOperation(
            "a time without a date requires gql_time or gql_local_time".into(),
        )),
        DataType::String | DataType::Time | DataType::Struct(_) | DataType::List(_)
            if kind != Input::Legacy =>
        {
            let years = columns[1].cast(&DataType::Int32)?;
            let years = years.i32()?;
            let epoch: PolarsResult<Int64Chunked> = (0..input.len())
                .map(|i| {
                    let value = input.get(i)?;
                    if value.is_null() {
                        return Ok(None);
                    }
                    let year =
                        years
                            .get(if years.len() == 1 { 0 } else { i })
                            .ok_or_else(|| {
                                PolarsError::InvalidOperation(
                                    "missing calendar default year".into(),
                                )
                            })?;
                    let parsed = if let Some(s) = value.get_str() {
                        let millis = if s.as_bytes().get(2) == Some(&b':') {
                            clock::parse(year, s)
                        } else {
                            iso_millis(s)
                        };
                        millis.ok_or_else(|| {
                            PolarsError::ComputeError(
                                format!("invalid ISO time, date or datetime: {s}").into(),
                            )
                        })
                    } else if let AnyValue::Time(ns) = value {
                        clock::from_nanos(year, ns).ok_or_else(|| {
                            PolarsError::InvalidOperation("time outside the day".into())
                        })
                    } else {
                        components::instant(value, year)
                    };
                    if strict {
                        parsed.map(Some)
                    } else {
                        Ok(parsed.ok())
                    }
                })
                .collect();
            epoch?
                .into_column()
                .with_name(input.name().clone())
                .strict_cast(&dtype)
        }
        DataType::Date | DataType::Datetime(..) | DataType::Null => input.strict_cast(&dtype),
        t if t.is_integer() => {
            if !strict {
                let epoch = input.cast(&DataType::Int64)?;
                let valid: Int64Chunked = epoch
                    .i64()?
                    .iter()
                    .map(|ms| ms.filter(|&ms| DateTime::from_timestamp_millis(ms).is_some()))
                    .collect();
                return valid
                    .into_column()
                    .with_name(input.name().clone())
                    .strict_cast(&dtype);
            }
            let epoch = input.strict_cast(&DataType::Int64)?;
            if epoch
                .i64()?
                .iter()
                .flatten()
                .any(|ms| DateTime::from_timestamp_millis(ms).is_none())
            {
                return Err(PolarsError::InvalidOperation(
                    "epoch milliseconds outside calendar range".into(),
                ));
            }
            epoch.strict_cast(&dtype)
        }
        t => Err(PolarsError::InvalidOperation(
            format!(
                "expected ISO text, epoch milliseconds, temporal value or component Map, got {t}"
            )
            .into(),
        )),
    }
}

pub(crate) static DURATION: LazyLock<Builtin> =
    LazyLock::new(|| duration_builtin("organon.calendar_duration.v1", true));

fn duration_builtin(name: &'static str, strict: bool) -> Builtin {
    Builtin {
        name,
        arity: 1,
        implementation: Arc::new(BaseColumnUdf::new(
            move |columns: &mut [Column]| duration(columns, strict),
            |_: &Schema, fields: &[Field]| {
                Ok(Field::new(
                    fields[0].name().clone(),
                    DataType::Struct(duration_fields()),
                ))
            },
        )),
    }
}

fn duration_fields() -> Vec<Field> {
    [
        "years",
        "months",
        "weeks",
        "days",
        "hours",
        "minutes",
        "seconds",
        "milliseconds",
        "nanoseconds",
        "totalMonths",
        "totalDays",
        "totalSeconds",
    ]
    .into_iter()
    .map(|name| Field::new(name.into(), DataType::Int64))
    .chain([Field::new("formatted".into(), DataType::String)])
    .collect()
}

fn duration(columns: &mut [Column], strict: bool) -> PolarsResult<Column> {
    let input = &columns[0];
    let fields = duration_fields();
    let dtype = DataType::Struct(fields.clone());
    if input.dtype() == &DataType::Null {
        return Ok(Column::full_null(input.name().clone(), input.len(), &dtype));
    }
    let rows = (0..input.len())
        .map(|i| {
            let value = input.get(i)?;
            let parsed = if value.is_null() {
                return Ok(AnyValue::Null);
            } else if let Some(text) = value.get_str() {
                duration::parse(text)
            } else {
                components::duration(value)
            };
            let (parts, formatted) = match parsed {
                Ok(parsed) => parsed,
                Err(_) if !strict => return Ok(AnyValue::Null),
                Err(err) => return Err(err),
            };
            let values = parts
                .into_iter()
                .map(AnyValue::Int64)
                .chain([AnyValue::StringOwned(formatted.into())])
                .collect();
            Ok(AnyValue::StructOwned(Box::new((values, fields.clone()))))
        })
        .collect::<PolarsResult<Vec<_>>>()?;
    Ok(Series::from_any_values_and_dtype(input.name().clone(), &rows, &dtype, true)?.into_column())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::{col, lit, record, GDSDataFrame, GDSPlan};
    use polars::prelude::NamedFrom;

    #[test]
    fn instant_plans_restore_both_legacy_and_captured_year_inputs(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let source = GDSDataFrame::from_series(vec![
            Series::new("iso".into(), ["2000-02-29", "2000-02-28"]),
            Series::new("day".into(), [29i64, 28]),
        ])?;
        let parts = record(vec![lit(2i64).alias("month"), col("day").alias("day")]);
        let plan = source
            .lazy()
            .select_exprs(vec![
                LEGACY_INSTANT.call(vec![col("iso")]).alias("legacy"),
                INSTANT.call(vec![parts, lit(2000i32)]).alias("current"),
            ])
            .prepare()?;
        let restored = GDSPlan::from_bytes(&plan.plan().to_bytes()?)?.collect_frame()?;
        assert!(restored.equals(&plan.collect_frame()?));
        assert!(restored
            .column("legacy")?
            .equals(&restored.column("current")?));
        assert_eq!(restored.column("current")?.null_count(), 0);
        Ok(())
    }
}
