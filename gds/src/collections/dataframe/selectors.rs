//! Rust counterparts of `polars-python/src/expr/selector.rs`. Both clients
//! hand Polars a selector expression, including for deferred inputs.

pub use polars::prelude::TimeUnit;
use polars::prelude::{DataFrame, DataType, Expr, PolarsError, PolarsResult};
use polars_plan::dsl::{DataTypeSelector as D, Selector as Native};
pub use polars_plan::dsl::{TimeUnitSet, TimeZoneSet};
use regex::Regex;
use std::sync::Arc;

/// A selector stays in the plan until Polars resolves the input schema.
#[derive(Debug, Clone)]
pub struct Selector(Native);

impl Selector {
    pub fn as_expr(&self) -> Expr {
        self.0.clone().as_expr()
    }

    pub fn by_name(names: &[&str], strict: bool, expand_patterns: bool) -> Self {
        Self(polars_plan::dsl::functions::by_name(
            names.iter().copied(),
            strict,
            expand_patterns,
        ))
    }

    pub fn by_index(indices: &[i64], strict: bool) -> Self {
        Self(Native::ByIndex {
            indices: indices.into(),
            strict,
        })
    }

    pub fn first(strict: bool) -> Self {
        Self::by_index(&[0], strict)
    }

    pub fn last(strict: bool) -> Self {
        Self::by_index(&[-1], strict)
    }

    pub fn empty() -> Self {
        Self(Native::Empty)
    }

    pub fn union(&self, other: &Self) -> Self {
        Self(self.0.clone() | other.0.clone())
    }

    pub fn intersect(&self, other: &Self) -> Self {
        Self(self.0.clone() & other.0.clone())
    }

    pub fn difference(&self, other: &Self) -> Self {
        Self(self.0.clone() - other.0.clone())
    }

    pub fn exclusive_or(&self, other: &Self) -> Self {
        Self(self.0.clone() ^ other.0.clone())
    }

    fn inner_dtype(&self) -> PolarsResult<Arc<D>> {
        // Polars 0.55.2 to_dtype_selector lowers Intersect to ExclusiveOr.
        // Recurse through set operations until we can use the fixed upstream version.
        fn convert(s: &Native) -> PolarsResult<Arc<D>> {
            let dtype = match s {
                Native::Intersect(l, r) => D::Intersect(convert(l)?, convert(r)?),
                Native::Union(l, r) => D::Union(convert(l)?, convert(r)?),
                Native::Difference(l, r) => D::Difference(convert(l)?, convert(r)?),
                Native::ExclusiveOr(l, r) => D::ExclusiveOr(convert(l)?, convert(r)?),
                _ => s.to_dtype_selector().ok_or_else(|| {
                    PolarsError::InvalidOperation("expected a datatype selector".into())
                })?,
            };
            Ok(Arc::new(dtype))
        }
        convert(&self.0)
    }

    pub fn datetime(units: TimeUnitSet, zones: TimeZoneSet) -> Self {
        Self(D::Datetime(units, zones).as_selector())
    }

    pub fn duration(units: TimeUnitSet) -> Self {
        Self(D::Duration(units).as_selector())
    }

    /// Hash the native selector for in-process comparisons only.
    pub fn hash(&self) -> u64 {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut hasher = DefaultHasher::new();
        self.0.hash(&mut hasher);
        hasher.finish()
    }

    pub fn list(inner: Option<&Self>) -> PolarsResult<Self> {
        let dtype = inner.map(Self::inner_dtype).transpose()?;
        Ok(Self(D::List(dtype).as_selector()))
    }

    pub fn array(inner: Option<&Self>, width: Option<usize>) -> PolarsResult<Self> {
        let dtype = inner.map(Self::inner_dtype).transpose()?;
        Ok(Self(D::Array(dtype, width).as_selector()))
    }

    pub fn or(self, other: Selector) -> Self {
        Self(self.0 | other.0)
    }

    pub fn and(self, other: Selector) -> Self {
        Self(self.0 & other.0)
    }

    pub fn exclude(self, other: Selector) -> Self {
        Self(self.0 - other.0)
    }
}

impl std::ops::Not for Selector {
    type Output = Self;
    fn not(self) -> Self {
        Self(!self.0)
    }
}

pub fn all() -> Selector {
    Selector(Native::Wildcard)
}

pub fn selector_all() -> Selector {
    all()
}

/// Select exact names in caller order.
pub fn by_name(names: &[&str]) -> Selector {
    Selector::by_name(names, true, false)
}

pub fn by_name_optional(names: &[&str]) -> Selector {
    Selector::by_name(names, false, false)
}

pub fn selector_by_name(names: &[&str]) -> Selector {
    by_name(names)
}

pub fn by_index(indices: &[i64]) -> Selector {
    Selector::by_index(indices, true)
}

fn literal_pattern(values: &[&str], start: &str, end: &str) -> Selector {
    if values.is_empty() {
        return Selector::empty();
    }
    let patterns = values.iter().map(|s| regex::escape(s)).collect::<Vec<_>>();
    Selector(Native::Matches(
        format!("{start}(?:{}){end}", patterns.join("|")).into(),
    ))
}

pub fn starts_with(prefix: &str) -> Selector {
    starts_with_any(&[prefix])
}

pub fn selector_starts_with(prefix: &str) -> Selector {
    starts_with(prefix)
}

pub fn starts_with_any(prefixes: &[&str]) -> Selector {
    literal_pattern(prefixes, "^", "")
}

pub fn ends_with(suffix: &str) -> Selector {
    ends_with_any(&[suffix])
}

pub fn ends_with_any(suffixes: &[&str]) -> Selector {
    literal_pattern(suffixes, "", "$")
}

pub fn contains(needle: &str) -> Selector {
    contains_any(&[needle])
}

pub fn selector_contains(needle: &str) -> Selector {
    contains(needle)
}

pub fn contains_any(needles: &[&str]) -> Selector {
    literal_pattern(needles, "", "")
}

pub fn matches(pattern: &str) -> Result<Selector, regex::Error> {
    Regex::new(pattern)?;
    Ok(Selector(Native::Matches(pattern.into())))
}

/// Selector helper: explicit prefix for regex selection.
pub fn selector_matches(pattern: &str) -> Result<Selector, regex::Error> {
    matches(pattern)
}

/// Select columns with alphabetic names.
pub fn alpha(ascii_only: bool, ignore_spaces: bool) -> Result<Selector, regex::Error> {
    let re_alpha = if ascii_only {
        r"a-zA-Z"
    } else {
        r"\p{Alphabetic}"
    };
    let re_space = if ignore_spaces { " " } else { "" };
    let pattern = format!("^[{re_alpha}{re_space}]+$");
    matches(&pattern)
}

/// Select columns with alphanumeric names.
pub fn alphanumeric(ascii_only: bool, ignore_spaces: bool) -> Result<Selector, regex::Error> {
    let re_alpha = if ascii_only {
        r"a-zA-Z"
    } else {
        r"\p{Alphabetic}"
    };
    let re_digit = if ascii_only { "0-9" } else { r"\d" };
    let re_space = if ignore_spaces { " " } else { "" };
    let pattern = format!("^[{re_alpha}{re_digit}{re_space}]+$");
    matches(&pattern)
}

/// Select columns with digit-only names.
pub fn digit(ascii_only: bool) -> Result<Selector, regex::Error> {
    let re_digit = if ascii_only { "[0-9]" } else { r"\d" };
    let pattern = format!("^{re_digit}+$");
    matches(&pattern)
}

/// Select columns by dtype.
pub fn by_dtype(dtypes: &[DataType]) -> Selector {
    Selector(polars_plan::dsl::functions::dtype_cols(dtypes).as_selector())
}

/// Selector helper: explicit prefix for dtype selection.
pub fn selector_by_dtype(dtypes: &[DataType]) -> Selector {
    by_dtype(dtypes)
}

/// Select numeric columns (integers and floats).
pub fn numeric() -> Selector {
    Selector(D::Numeric.as_selector())
}

/// Selector helper: explicit prefix for numeric selection.
pub fn selector_numeric() -> Selector {
    numeric()
}

/// Select integer columns (signed + unsigned).
pub fn integer() -> Selector {
    Selector(D::Integer.as_selector())
}

/// Select signed integer columns.
pub fn signed_integer() -> Selector {
    Selector(D::SignedInteger.as_selector())
}

/// Select unsigned integer columns.
pub fn unsigned_integer() -> Selector {
    Selector(D::UnsignedInteger.as_selector())
}

/// Select float columns.
pub fn float() -> Selector {
    Selector(D::Float.as_selector())
}

/// Select boolean columns.
pub fn boolean() -> Selector {
    by_dtype(&[DataType::Boolean])
}

/// Select string columns.
pub fn string() -> Selector {
    by_dtype(&[DataType::String])
}

/// Selector helper: explicit prefix for string selection.
pub fn selector_string() -> Selector {
    string()
}

/// Select string and categorical columns.
pub fn string_with_categorical() -> Selector {
    string().or(categorical())
}

/// Select binary columns.
pub fn binary() -> Selector {
    by_dtype(&[DataType::Binary, DataType::BinaryOffset])
}

/// Select temporal columns (date, datetime, time, duration).
pub fn temporal() -> Selector {
    Selector(D::Temporal.as_selector())
}

/// Selector helper: explicit prefix for temporal selection.
pub fn selector_temporal() -> Selector {
    temporal()
}

/// Select date columns.
pub fn date() -> Selector {
    by_dtype(&[DataType::Date])
}

/// Select datetime columns.
pub fn datetime() -> Selector {
    Selector::datetime(TimeUnitSet::all(), TimeZoneSet::Any)
}

/// Select time columns.
pub fn time() -> Selector {
    by_dtype(&[DataType::Time])
}

/// Select duration columns.
pub fn duration() -> Selector {
    Selector::duration(TimeUnitSet::all())
}

/// Select categorical columns.
pub fn categorical() -> Selector {
    Selector(D::Categorical.as_selector())
}

/// Select enum columns.
pub fn enum_() -> Selector {
    Selector(D::Enum.as_selector())
}

/// Select decimal columns.
pub fn decimal() -> Selector {
    Selector(D::Decimal.as_selector())
}

/// Select object columns.
pub fn object() -> Selector {
    Selector(D::Object.as_selector())
}

/// Select list columns.
pub fn list() -> Selector {
    Selector(D::List(None).as_selector())
}

/// Select array columns.
pub fn array() -> Selector {
    Selector(D::Array(None, None).as_selector())
}

/// Select struct columns.
pub fn structure() -> Selector {
    Selector(D::Struct.as_selector())
}

/// Spelling used by the Rust PySelector binding.
pub fn struct_() -> Selector {
    structure()
}

/// Select struct columns.
pub fn record() -> Selector {
    structure()
}

/// Select nested columns (list/array/struct).
pub fn nested() -> Selector {
    Selector(D::Nested.as_selector())
}

/// Select first column.
pub fn first() -> Selector {
    Selector::first(true)
}

/// Select last column.
pub fn last() -> Selector {
    Selector::last(true)
}

/// Resolve explicitly for schema inspection. Execution uses `Selector::as_expr`.
pub fn expand_selector(df: &DataFrame, selector: &Selector) -> PolarsResult<Vec<String>> {
    let columns = selector
        .0
        .clone()
        .into_columns(df.schema(), &Default::default())?;
    Ok(columns.into_iter().map(|name| name.to_string()).collect())
}
