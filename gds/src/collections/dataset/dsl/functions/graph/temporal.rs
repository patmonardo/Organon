//! FlowQuery calendar records over Polars datetime expressions.
//! Zone-free inputs use UTC. Local views carry a query-specified zone so a
//! saved Path has the same meaning on machines in different time zones.
use crate::collections::dataframe::{
    expressions::datetime::ExprDateTime,
    lit,
    pl::{TimeZone, NULL},
    record, row_functions, when, GDSExpr,
};

/// Snapshot the clock in epoch milliseconds when building the expression.
/// Clone this expression to share one instant. For a fresh time per run,
/// pass a statement argument instead.
pub fn gql_timestamp() -> GDSExpr {
    lit(chrono::Utc::now().timestamp_millis())
}

/// UTC date at midnight. Accepts ISO text, integer epoch milliseconds,
/// Polars Date or Datetime, or a component Map or record. All views
/// interpret components in UTC before applying any requested display zone.
/// Missing components default to January 1 of the captured year at midnight.
pub fn gql_date(value: GDSExpr) -> GDSExpr {
    calendar(value, View::Date, None)
}

pub fn gql_datetime(value: GDSExpr) -> GDSExpr {
    calendar(value, View::DateTime, None)
}

pub fn gql_local_datetime(value: GDSExpr, zone: TimeZone) -> GDSExpr {
    calendar(value, View::DateTime, Some(zone))
}

/// UTC clock. Also accepts Polars Time and `HH:MM[:SS[.fraction]]` with an
/// optional Z or signed HH:MM offset. Output precision is milliseconds.
pub fn gql_time(value: GDSExpr) -> GDSExpr {
    calendar(value, View::Time, None)
}

/// Display the clock in a named zone. Times without a date use January 1
/// of the captured year. Supply a datetime for date-specific zone offsets.
pub fn gql_local_time(value: GDSExpr, zone: TimeZone) -> GDSExpr {
    calendar(value, View::Time, Some(zone))
}

#[derive(Clone, Copy, PartialEq)]
enum View {
    Date,
    DateTime,
    Time,
}

fn calendar(value: GDSExpr, view: View, zone: Option<TimeZone>) -> GDSExpr {
    let present = value.clone().is_not_null();
    // FlowQuery defaults a missing component year to the current year.
    // Put that choice in the plan so a replay after New Year cannot change it.
    use chrono::Datelike;
    let normalize = if view == View::Time {
        &row_functions::CLOCK
    } else {
        &row_functions::INSTANT
    };
    let instant = normalize.call(vec![value, lit(chrono::Utc::now().year())]);
    let utc = zone.is_none();
    let local = match zone {
        Some(zone) => ExprDateTime::new(instant.clone()).convert_time_zone(zone),
        None => instant.clone(),
    };
    let dt = || ExprDateTime::new(local.clone());
    let mut fields = Vec::new();
    if view != View::Time {
        fields.extend([
            dt().year().alias("year"),
            dt().month().alias("month"),
            dt().day().alias("day"),
        ]);
    }
    if view != View::Date {
        fields.extend([
            dt().hour().alias("hour"),
            dt().minute().alias("minute"),
            dt().second().alias("second"),
            dt().millisecond().alias("millisecond"),
        ]);
    }
    if view != View::Time {
        let millis = if view == View::Date {
            ExprDateTime::new(dt().date()).timestamp_ms()
        } else {
            dt().timestamp_ms()
        };
        fields.push(millis.clone().alias("epochMillis"));
        if view == View::DateTime {
            fields.push(millis.floor_div(lit(1000i64)).alias("epochSeconds"));
        }
        fields.extend([
            dt().weekday().alias("dayOfWeek"),
            dt().ordinal_day().alias("dayOfYear"),
            dt().quarter().alias("quarter"),
        ]);
    }
    let format = match view {
        View::Date => "%Y-%m-%d",
        View::DateTime if utc => "%Y-%m-%dT%H:%M:%S%.3fZ",
        View::DateTime => "%Y-%m-%dT%H:%M:%S%.3f",
        View::Time if utc => "%H:%M:%S%.3fZ",
        View::Time => "%H:%M:%S%.3f",
    };
    fields.push(dt().strftime(format).alias("formatted"));
    when(present).then(record(fields)).otherwise(lit(NULL))
}

/// Build a signed calendar duration from text, a component Map or a record.
/// Give the entire string a sign or sign individual components. Years and
/// months together must resolve to whole months. A fractional day uses
/// 24 hours. Components from years through seconds accept nine decimal places.
pub fn gql_duration(value: GDSExpr) -> GDSExpr {
    row_functions::DURATION.call(vec![value])
}
