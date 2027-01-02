//! Signed calendar durations. Whole months, whole days and elapsed time
//! stay separate. Text and component Maps share the exact same arithmetic.
use super::{decimal_nanos, LazyLock, PolarsError, PolarsResult};

pub(super) fn parse(text: &str) -> PolarsResult<([i64; 12], String)> {
    let (parts, fractions) = parse_parts(text).ok_or_else(|| {
        PolarsError::ComputeError(format!("invalid ISO calendar duration: {text}").into())
    })?;
    build(parts, fractions)
}

fn parse_parts(text: &str) -> Option<([i64; 9], [i64; 7])> {
    static ISO: LazyLock<regex::Regex> = LazyLock::new(|| {
        let number = r"([+-]?[0-9]+(?:\.[0-9]{1,9})?)";
        regex::Regex::new(&format!(
            r"^P(?:{number}Y)?(?:{number}M)?(?:{number}W)?(?:{number}D)?(?:T(?:{number}H)?(?:{number}M)?(?:{number}S)?)?$"
        )).expect("calendar duration expression")
    });
    // A leading sign applies to the entire duration. Mixed signs belong
    // on individual components and cannot be combined with a leading sign.
    let unsigned = text.strip_prefix(['+', '-']);
    let body = unsigned.unwrap_or(text);
    if body == "P" || body.ends_with('T') {
        return None;
    }
    let captures = ISO.captures(body)?;
    let mut whole = [0; 9];
    let mut fractions = [0; 7];
    for (i, field) in captures.iter().skip(1).enumerate() {
        let Some(value) = field else { continue };
        let value = value.as_str();
        if unsigned.is_some() && value.starts_with(['+', '-']) {
            return None;
        }
        let negative = text.starts_with('-') || value.starts_with('-');
        let magnitude = value.strip_prefix(['+', '-']).unwrap_or(value);
        let (integer, fraction) = magnitude.split_once('.').unwrap_or((magnitude, ""));
        // The magnitude of i64::MIN does not fit in a positive i64.
        let n = i128::from(integer.parse::<u64>().ok()?);
        whole[i] = i64::try_from(if negative { -n } else { n }).ok()?;
        if !fraction.is_empty() {
            let digits = decimal_nanos(fraction)?;
            fractions[i] = if negative { -digits } else { digits };
        }
    }
    Some((whole, fractions))
}

const SCALE: i128 = 1_000_000_000;

fn checked(value: i128) -> PolarsResult<i64> {
    i64::try_from(value)
        .map_err(|_| PolarsError::InvalidOperation("duration component totals overflow".into()))
}

pub(super) fn build(
    [years, months, weeks, days, hours, minutes, seconds, ms, ns]: [i64; 9],
    fractions: [i64; 7],
) -> PolarsResult<([i64; 12], String)> {
    let [yr, mo, wk, day, hr, min, sec] = fractions.map(i128::from);
    let extra_months = yr * 12 + mo;
    if extra_months % SCALE != 0 {
        return Err(PolarsError::InvalidOperation(
            "duration years and months must resolve to whole months".into(),
        ));
    }
    let months = checked(i128::from(months) + extra_months / SCALE)?;
    let total_months = checked(i128::from(years) * 12 + i128::from(months))?;

    // Split only the fractional part into smaller units. A fractional day
    // uses 24 nominal hours. Whole calendar days never enter totalSeconds.
    let split = |whole: i64, extra: i128| -> PolarsResult<_> {
        let scaled = i128::from(whole) * SCALE + extra;
        Ok((checked(scaled / SCALE)?, scaled % SCALE))
    };
    let (days, rem) = split(days, wk * 7 + day)?;
    let total_days = checked(i128::from(weeks) * 7 + i128::from(days))?;
    let (hours, rem) = split(hours, rem * 24 + hr)?;
    let (minutes, rem) = split(minutes, rem * 60 + min)?;
    let (seconds, fraction) = split(
        seconds,
        rem * 60 + sec + i128::from(ms) * 1_000_000 + i128::from(ns),
    )?;
    let fraction = fraction as i64;
    let total_seconds =
        checked(i128::from(hours) * 3600 + i128::from(minutes) * 60 + i128::from(seconds))?;
    let formatted = format_duration([
        years, months, weeks, days, hours, minutes, seconds, fraction,
    ]);
    Ok((
        [
            years,
            months,
            weeks,
            total_days,
            hours,
            minutes,
            seconds,
            fraction / 1_000_000,
            fraction % 1_000_000,
            total_months,
            total_days,
            total_seconds,
        ],
        formatted,
    ))
}

fn format_duration(parts: [i64; 8]) -> String {
    if parts == [0; 8] {
        return "PT0S".into();
    }
    let negative = parts.iter().all(|&part| part <= 0);
    let mut text = String::from(if negative { "-P" } else { "P" });
    let [years, months, weeks, days, hours, minutes, seconds, fraction] = parts.map(|v| {
        if negative {
            -i128::from(v)
        } else {
            i128::from(v)
        }
    });
    for (value, unit) in [(years, 'Y'), (months, 'M'), (weeks, 'W'), (days, 'D')] {
        if value != 0 {
            text.push_str(&format!("{value}{unit}"));
        }
    }
    if [hours, minutes, seconds, fraction] != [0; 4] {
        text.push('T');
        for (value, unit) in [(hours, 'H'), (minutes, 'M')] {
            if value != 0 {
                text.push_str(&format!("{value}{unit}"));
            }
        }
        if fraction != 0 {
            if seconds == 0 && fraction < 0 {
                text.push('-');
            }
            let sub = format!("{:09}", fraction.abs());
            let end = sub.trim_end_matches('0').len().max(3);
            text.push_str(&format!("{seconds}.{}S", &sub[..end]));
        } else if seconds != 0 {
            text.push_str(&format!("{seconds}S"));
        }
    }
    text
}
