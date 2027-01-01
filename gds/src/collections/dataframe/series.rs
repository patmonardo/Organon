//! Frame's Series client. See `polars-python/src/series/general.rs`.

mod manipulation;
use polars::prelude::{AnyValue, DataType, NamedFrom, PolarsError, PolarsResult, Series};

use crate::collections::dataframe::namespaces::array::ArrayNameSpace;
use crate::collections::dataframe::namespaces::binary::BinaryNameSpace;
use crate::collections::dataframe::namespaces::categorical::CategoricalNameSpace;
use crate::collections::dataframe::namespaces::datetime::DateTimeNameSpace;
use crate::collections::dataframe::namespaces::ext::ExtNameSpace;
use crate::collections::dataframe::namespaces::list::ListNameSpace;
use crate::collections::dataframe::namespaces::map::MapNameSpace;
use crate::collections::dataframe::namespaces::string::StringNameSpace;
use crate::collections::dataframe::namespaces::structure::StructNameSpace;
use crate::collections::dataframe::utils::getitem::normalize_index;
use crate::collections::dataframe::utils::udfs::{
    suggest_from_function_name, MapTarget, UdfError, UdfRewriteSuggestion,
};

/// Python-shaped Series facade for the Collections SDK.
#[derive(Debug, Clone)]
pub struct GDSSeries {
    series: Series,
}

impl From<&GDSSeries> for GDSSeries {
    fn from(value: &GDSSeries) -> Self {
        value.clone()
    }
}

impl From<Series> for GDSSeries {
    fn from(value: Series) -> Self {
        Self::new(value)
    }
}

impl From<&Series> for GDSSeries {
    fn from(value: &Series) -> Self {
        Self::new(value.clone())
    }
}

pub(super) fn check_lengths(left: usize, right: usize, broadcast_left: bool) -> PolarsResult<()> {
    if left == right || right == 1 || (broadcast_left && left == 1) {
        return Ok(());
    }
    Err(PolarsError::ShapeMismatch(
        format!("cannot pair {left} rows with {right} values. Supply one value or one per row")
            .into(),
    ))
}

impl From<bool> for GDSSeries {
    fn from(value: bool) -> Self {
        Self::from("literal", &[value][..])
    }
}

impl From<&str> for GDSSeries {
    fn from(value: &str) -> Self {
        Self::from("literal", &[value][..])
    }
}

impl From<String> for GDSSeries {
    fn from(value: String) -> Self {
        value.as_str().into()
    }
}

macro_rules! series_ns_getter {
    ($method:ident, $ns:ident) => {
        pub fn $method(&self) -> $ns {
            $ns::new(self.series.clone())
        }
    };
}

impl GDSSeries {
    pub fn new(series: Series) -> Self {
        Self { series }
    }

    pub fn from<T, Phantom>(name: &str, values: T) -> Self
    where
        Series: NamedFrom<T, Phantom>,
        Phantom: ?Sized,
    {
        Self {
            series: Series::new(name.into(), values),
        }
    }

    /// One string list per row, including typed empty lists.
    pub fn from_list_str(name: &str, rows: &[&[&str]]) -> Self {
        if rows.is_empty() {
            return Self::new(Series::new_empty(
                name.into(),
                &DataType::List(Box::new(DataType::String)),
            ));
        }
        let lists: Vec<_> = rows
            .iter()
            .map(|values| Series::new("".into(), *values))
            .collect();
        Self::from(name, lists.as_slice())
    }

    pub fn from_list_i64(name: &str, values: &[Vec<i64>]) -> Self {
        Self {
            series: series_list_i64(name, values),
        }
    }

    pub fn series(&self) -> &Series {
        &self.series
    }

    pub fn into_series(self) -> Series {
        self.series
    }

    pub fn name(&self) -> &str {
        self.series.name()
    }

    pub fn dtype(&self) -> &DataType {
        self.series.dtype()
    }

    pub fn len(&self) -> usize {
        self.series.len()
    }

    pub fn is_empty(&self) -> bool {
        self.series.is_empty()
    }

    pub fn null_count(&self) -> usize {
        self.series.null_count()
    }

    pub fn has_nulls(&self) -> bool {
        self.series.has_nulls()
    }

    /// Compare values, treating corresponding nulls as equal.
    pub fn equals(&self, other: &Self) -> bool {
        self.equals_with_options(other, false, false, true)
    }

    pub fn equals_with_options(
        &self,
        other: &Self,
        check_dtypes: bool,
        check_names: bool,
        null_equal: bool,
    ) -> bool {
        if (check_dtypes && self.dtype() != other.dtype())
            || (check_names && self.name() != other.name())
        {
            return false;
        }
        if null_equal {
            self.series.equals_missing(&other.series)
        } else {
            self.series.equals(&other.series)
        }
    }

    /// Keep only the values where the mask is true.
    pub fn filter(&self, mask: &Self) -> PolarsResult<Self> {
        check_lengths(self.len(), mask.len(), false)?;
        self.series.filter(mask.series.bool()?).map(Self::new)
    }

    /// Drop the true entries, retaining both false and unknown entries.
    pub fn remove(&self, mask: &Self) -> PolarsResult<Self> {
        mask.series.bool()?;
        self.filter(&mask.neq_missing(true)?)
    }

    pub fn get_index(&self, index: usize) -> PolarsResult<AnyValue<'_>> {
        self.series.get(index)
    }

    pub fn get_index_signed(&self, index: isize) -> PolarsResult<AnyValue<'_>> {
        self.get_index(normalize_index(index as i64, self.len())?)
    }

    pub fn gather_with_series(&self, indices: &Self) -> PolarsResult<Self> {
        self.series.take(indices.series.idx()?).map(Self::new)
    }

    series_ns_getter!(bin, BinaryNameSpace);

    series_ns_getter!(cat, CategoricalNameSpace);

    series_ns_getter!(str, StringNameSpace);

    series_ns_getter!(list, ListNameSpace);

    series_ns_getter!(map, MapNameSpace);

    series_ns_getter!(dt, DateTimeNameSpace);

    series_ns_getter!(structure, StructNameSpace);

    pub fn struct_(&self) -> StructNameSpace {
        self.structure()
    }

    pub fn record(&self) -> StructNameSpace {
        self.structure()
    }

    series_ns_getter!(arr, ArrayNameSpace);

    series_ns_getter!(ext, ExtNameSpace);

    /// Suggest a native expression rewrite for a Series-level UDF name.
    ///
    /// This is a Rust-side analogue of py-polars inefficient-map guidance.
    pub fn suggest_udf_rewrite(
        &self,
        function_name: &str,
    ) -> Result<Option<UdfRewriteSuggestion>, UdfError> {
        suggest_from_function_name(function_name, self.name(), MapTarget::Series)
    }
}

pub fn series_list_i64(name: &str, values: &[Vec<i64>]) -> Series {
    let inner: Vec<Series> = values
        .iter()
        .map(|value| {
            if value.is_empty() {
                Series::new_empty("".into(), &DataType::Int64)
            } else {
                Series::new("".into(), value.as_slice())
            }
        })
        .collect();
    Series::new(name.into(), inner.as_slice())
}

pub fn series<T, Phantom>(name: &str, values: T) -> Series
where
    Series: NamedFrom<T, Phantom>,
    Phantom: ?Sized,
{
    Series::new(name.into(), values)
}
