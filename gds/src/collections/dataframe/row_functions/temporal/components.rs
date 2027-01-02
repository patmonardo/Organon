//! Temporal fields can arrive as a typed property Map or a fixed-schema
//! record from LOAD or WITH. Read one row without coercing fields to text.
use super::{AnyValue, DataType, PolarsError, PolarsResult};
use crate::collections::dataframe::property_map;
use chrono::NaiveDate;

fn invalid(message: impl Into<String>) -> PolarsError {
    PolarsError::InvalidOperation(message.into().into())
}

/// Only the leading fields with an entry in fractions accept decimals.
/// Store their signed billionths separately from the integral parts.
/// A missing or null component takes its default. A null parent is handled
/// by the caller before unpacking the row.
fn read<const N: usize>(
    value: AnyValue<'_>,
    names: [&str; N],
    mut parts: [i64; N],
    fractions: &mut [i64],
) -> PolarsResult<[i64; N]> {
    let mut seen = [false; N];
    let mut set = |key: &str, value: AnyValue<'_>| -> PolarsResult<()> {
        let Some(i) = names.iter().position(|&name| name == key) else {
            return Err(invalid(format!("unknown temporal component '{key}'")));
        };
        if seen[i] {
            return Err(invalid(format!("duplicate temporal component '{key}'")));
        }
        seen[i] = true;
        if value.is_null() {
            return Ok(());
        }
        let bad = || invalid(format!("invalid temporal component '{key}': {value}"));
        if !value.is_primitive_numeric() {
            return Err(bad());
        }
        let whole = value.extract::<i64>().ok_or_else(bad)?;
        if value.is_float() {
            let number = value.extract::<f64>().ok_or_else(bad)?;
            if number.fract() != 0.0 {
                let fraction = fractions.get_mut(i).ok_or_else(bad)?;
                // Read the shortest decimal in the original float precision.
                let decimal = match value {
                    AnyValue::Float32(n) => n.to_string(),
                    _ => number.to_string(),
                };
                let (_, digits) = decimal.split_once('.').ok_or_else(bad)?;
                let digits = super::decimal_nanos(digits).ok_or_else(bad)?;
                *fraction = if number < 0.0 { -digits } else { digits };
            }
        }
        parts[i] = whole;
        Ok(())
    };
    match value {
        AnyValue::List(entries)
            if property_map::value_dtype(&DataType::List(Box::new(entries.dtype().clone())))
                .is_some() =>
        {
            let entries = entries.struct_()?;
            let keys = entries.field_by_name("key")?;
            let values = entries.field_by_name("value")?;
            for (i, key) in keys.str()?.iter().enumerate() {
                set(
                    key.ok_or_else(|| invalid("missing temporal component name"))?,
                    values.get(i)?,
                )?;
            }
        }
        AnyValue::Struct(_, _, fields) => {
            for (field, part) in fields.iter().zip(value._iter_struct_av()) {
                set(field.name(), part)?;
            }
        }
        AnyValue::StructOwned(fields) => {
            for (field, value) in fields.1.iter().zip(fields.0) {
                set(field.name(), value)?;
            }
        }
        _ => return Err(invalid("expected a temporal component Map or record")),
    }
    Ok(parts)
}

pub(super) fn instant(value: AnyValue<'_>, year: i32) -> PolarsResult<i64> {
    let parts = read(
        value,
        [
            "year",
            "month",
            "day",
            "hour",
            "minute",
            "second",
            "millisecond",
        ],
        [i64::from(year), 1, 1, 0, 0, 0, 0],
        &mut [],
    )?;
    let [year, month, day, hour, minute, second, millis] = parts;
    let date = || {
        // Chrono also represents leap seconds as milliseconds above 999.
        // The BaseFrame calendar has a distinct millisecond field in 0..1000.
        if !(0..1000).contains(&millis) {
            return None;
        }
        NaiveDate::from_ymd_opt(
            year.try_into().ok()?,
            month.try_into().ok()?,
            day.try_into().ok()?,
        )?
        .and_hms_milli_opt(
            hour.try_into().ok()?,
            minute.try_into().ok()?,
            second.try_into().ok()?,
            millis as u32,
        )
    };
    date()
        .map(|dt| dt.and_utc().timestamp_millis())
        .ok_or_else(|| {
            invalid(format!(
                "invalid UTC date or time: {year}-{month}-{day} {hour}:{minute}:{second}.{millis}"
            ))
        })
}

pub(super) fn duration(value: AnyValue<'_>) -> PolarsResult<([i64; 12], String)> {
    let mut fractions = [0; 7];
    let parts = read(
        value,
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
        ],
        [0; 9],
        &mut fractions,
    )?;
    super::duration::build(parts, fractions)
}
