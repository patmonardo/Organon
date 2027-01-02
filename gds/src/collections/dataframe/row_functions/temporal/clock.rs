//! A time without a date uses the same January 1 anchor as a clock Map.
//! Apply the source offset before Polars converts the instant to a display zone.
use chrono::{NaiveDate, NaiveTime};
use std::sync::LazyLock;

fn epoch(year: i32, clock: NaiveTime, offset_minutes: i64) -> Option<i64> {
    let date = NaiveDate::from_ymd_opt(year, 1, 1)?;
    let millis = date.and_time(clock).and_utc().timestamp_millis();
    millis.checked_sub(offset_minutes * 60_000)
}

pub(super) fn from_nanos(year: i32, nanos: i64) -> Option<i64> {
    if !(0..86_400_000_000_000).contains(&nanos) {
        return None;
    }
    let clock = NaiveTime::from_num_seconds_from_midnight_opt(
        (nanos / 1_000_000_000) as u32,
        (nanos % 1_000_000_000) as u32,
    )?;
    epoch(year, clock, 0)
}

pub(super) fn parse(year: i32, text: &str) -> Option<i64> {
    static CLOCK: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(concat!(
            r"^([0-9]{2}):([0-9]{2})(?::([0-9]{2})(?:\.([0-9]{1,9}))?)?",
            r"(?:[Zz]|([+-])([0-9]{2}):([0-9]{2}))?$"
        ))
        .expect("time with optional UTC offset")
    });
    let parts = CLOCK.captures(text)?;
    let number = |i| parts.get(i).map_or(Some(0u32), |s| s.as_str().parse().ok());
    let nanos = parts
        .get(4)
        .map_or(Some(0), |s| super::decimal_nanos(s.as_str()))?;
    let clock = NaiveTime::from_hms_nano_opt(number(1)?, number(2)?, number(3)?, nanos as u32)?;
    let hours = number(6)?;
    let minutes = number(7)?;
    if hours >= 24 || minutes >= 60 {
        return None;
    }
    let sign = if parts.get(5).is_some_and(|s| s.as_str() == "-") {
        -1
    } else {
        1
    };
    epoch(year, clock, sign * i64::from(hours * 60 + minutes))
}
