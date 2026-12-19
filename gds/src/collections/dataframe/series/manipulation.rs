//! Eager operations from `polars-python/src/series/general.rs`.
//! Transformations return a new Series. Only methods taking `&mut self`
//! change the input.
use super::{check_lengths, GDSSeries};
use crate::collections::dataframe::GDSDataFrame;
use polars::chunked_array::cast::CastOptions;
use polars::prelude::{
    AnyValue, DataType, IntoSeries, PolarsError, PolarsResult, ReshapeDimension, SortOptions,
    TimeUnit,
};
use polars::series::IsSorted;
use polars_ops::prelude::{
    MomentSeries, RoundSeries, SeriesMethods, ShrinkType, ToDummies, Utf8JsonPathImpl,
};

impl GDSSeries {
    /// Polars' tabular display of the Series.
    pub fn as_str(&self) -> String {
        format!("{:?}", self.series)
    }

    /// Limit displayed string values by Unicode scalar count, preserving nulls.
    pub fn get_fmt(&self, index: usize, limit: usize) -> PolarsResult<String> {
        let value = self.get_index(index)?;
        let text = value.to_string();
        if matches!(
            self.dtype(),
            DataType::String | DataType::Categorical(..) | DataType::Enum(..)
        ) {
            if let Some(inner) = text.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
                if let Some((end, _)) = inner.char_indices().nth(limit) {
                    return Ok(format!("\"{}…", &inner[..end]));
                }
            }
        }
        Ok(text)
    }

    pub fn rename(&mut self, name: &str) -> &mut Self {
        self.series.rename(name.into());
        self
    }

    pub fn alias(&self, name: &str) -> Self {
        Self::new(self.series.clone().with_name(name.into()))
    }

    pub fn to_frame(&self) -> PolarsResult<GDSDataFrame> {
        GDSDataFrame::from_series(vec![self.series.clone()])
    }

    pub fn clear(&self) -> Self {
        Self::new(self.series.clear())
    }

    pub fn head(&self, n: usize) -> Self {
        Self::new(self.series.head(Some(n)))
    }

    pub fn tail(&self, n: usize) -> Self {
        Self::new(self.series.tail(Some(n)))
    }

    /// A negative offset starts from the end. None runs to the end.
    pub fn slice(&self, offset: i64, length: Option<usize>) -> Self {
        Self::new(self.series.slice(offset, length.unwrap_or(usize::MAX)))
    }

    pub fn new_from_index(&self, index: usize, length: usize) -> PolarsResult<Self> {
        if index >= self.len() {
            return Err(PolarsError::OutOfBounds(
                format!("index {index} outside Series of length {}", self.len()).into(),
            ));
        }
        Ok(Self::new(self.series.new_from_index(index, length)))
    }

    pub fn append(&mut self, other: &Self) -> PolarsResult<&mut Self> {
        self.series.append(&other.series)?;
        Ok(self)
    }

    pub fn extend(&mut self, other: &Self) -> PolarsResult<&mut Self> {
        self.series.extend(&other.series)?;
        Ok(self)
    }

    pub fn n_chunks(&self) -> usize {
        self.series.n_chunks()
    }

    pub fn chunk_lengths(&self) -> Vec<usize> {
        self.series.chunk_lengths().collect()
    }

    pub fn get_chunks(&self) -> Vec<Self> {
        let mut offset = 0;
        self.series
            .chunk_lengths()
            .map(|len| {
                let chunk = self.slice(offset, Some(len));
                offset += len as i64;
                chunk
            })
            .collect()
    }

    pub fn rechunk(&self) -> Self {
        Self::new(self.series.rechunk())
    }

    pub fn estimated_size(&self) -> usize {
        self.series.estimated_size()
    }

    pub fn shrink_to_fit(&mut self) {
        self.series.shrink_to_fit()
    }

    pub fn shrink_dtype(&self) -> PolarsResult<Self> {
        self.series.shrink_type().map(Self::new)
    }

    /// Strict casts reject invalid values. Non-strict casts produce nulls.
    /// Numerical wrapping takes precedence when explicitly requested.
    pub fn cast(&self, dtype: &DataType, strict: bool, wrap_numerical: bool) -> PolarsResult<Self> {
        let how = if wrap_numerical {
            CastOptions::Overflowing
        } else if strict {
            CastOptions::Strict
        } else {
            CastOptions::NonStrict
        };
        self.series.cast_with_options(dtype, how).map(Self::new)
    }

    pub fn sort(
        &self,
        descending: bool,
        nulls_last: bool,
        multithreaded: bool,
    ) -> PolarsResult<Self> {
        self.series
            .sort(SortOptions {
                descending,
                nulls_last,
                multithreaded,
                ..Default::default()
            })
            .map(Self::new)
    }

    pub fn is_sorted(&self, descending: bool, nulls_last: bool) -> PolarsResult<bool> {
        self.series.is_sorted(SortOptions {
            descending,
            nulls_last,
            ..Default::default()
        })
    }

    pub fn is_sorted_ascending_flag(&self) -> bool {
        matches!(self.series.is_sorted_flag(), IsSorted::Ascending)
    }

    pub fn is_sorted_descending_flag(&self) -> bool {
        matches!(self.series.is_sorted_flag(), IsSorted::Descending)
    }

    /// Assert an existing order without sorting or checking the values.
    /// A false assertion can invalidate later computations.
    pub fn set_sorted_flag(&self, descending: bool) -> Self {
        let mut out = self.clone();
        out.series.set_sorted_flag(if descending {
            IsSorted::Descending
        } else {
            IsSorted::Ascending
        });
        out
    }

    /// Choose this Series where the mask is true and the other Series elsewhere.
    pub fn zip_with(&self, mask: &Self, other: &Self) -> PolarsResult<Self> {
        check_lengths(self.len(), other.len(), true)?;
        let len = if self.len() == 1 {
            other.len()
        } else {
            self.len()
        };
        check_lengths(len, mask.len(), true)?;
        self.series
            .zip_with(mask.series.bool()?, &other.series)
            .map(Self::new)
    }

    /// Replace matching values with one scalar, preserving the input name and dtype.
    pub fn set(&self, mask: &Self, value: impl Into<Self>) -> PolarsResult<Self> {
        let value = value.into();
        if value.len() != 1 {
            return Err(PolarsError::ShapeMismatch(
                "set expects a single replacement value".into(),
            ));
        }
        check_lengths(self.len(), mask.len(), false)?;
        let replacement = value.cast(self.dtype(), true, false)?;
        Ok(replacement.zip_with(mask, self)?.alias(self.name()))
    }

    pub fn bitand(&self, other: &Self) -> PolarsResult<Self> {
        check_lengths(self.len(), other.len(), true)?;
        (&self.series & &other.series).map(Self::new)
    }

    pub fn bitor(&self, other: &Self) -> PolarsResult<Self> {
        check_lengths(self.len(), other.len(), true)?;
        (&self.series | &other.series).map(Self::new)
    }

    pub fn bitxor(&self, other: &Self) -> PolarsResult<Self> {
        check_lengths(self.len(), other.len(), true)?;
        (&self.series ^ &other.series).map(Self::new)
    }

    pub fn not_(&self) -> PolarsResult<Self> {
        polars_ops::series::negate_bitwise(&self.series).map(Self::new)
    }

    pub fn floor(&self) -> PolarsResult<Self> {
        self.series.floor().map(Self::new)
    }

    pub fn dot(&self, other: &Self) -> PolarsResult<AnyValue<'static>> {
        if !self.dtype().is_primitive_numeric() || !other.dtype().is_primitive_numeric() {
            return Err(PolarsError::InvalidOperation(
                "dot requires two numeric Series".into(),
            ));
        }
        let products = self.mul(other)?;
        if self.dtype().is_float() || other.dtype().is_float() {
            products.series.sum::<f64>().map(AnyValue::Float64)
        } else {
            products.series.sum::<i64>().map(AnyValue::Int64)
        }
    }

    pub fn skew(&self, bias: bool) -> PolarsResult<Option<f64>> {
        self.series.skew(bias)
    }

    pub fn kurtosis(&self, fisher: bool, bias: bool) -> PolarsResult<Option<f64>> {
        self.series.kurtosis(fisher, bias)
    }

    pub fn value_counts(
        &self,
        sort: bool,
        parallel: bool,
        name: &str,
        normalize: bool,
    ) -> PolarsResult<GDSDataFrame> {
        self.series
            .value_counts(sort, parallel, name.into(), normalize)
            .map(GDSDataFrame::new)
    }

    pub fn to_dummies(
        &self,
        separator: Option<&str>,
        drop_first: bool,
        drop_nulls: bool,
    ) -> PolarsResult<GDSDataFrame> {
        self.series
            .to_dummies(separator, drop_first, drop_nulls)
            .map(GDSDataFrame::new)
    }

    pub fn get_list(&self, index: usize) -> Option<Self> {
        if index >= self.len() {
            return None;
        }
        self.series.list().ok()?.get_as_series(index).map(Self::new)
    }

    pub fn can_fast_explode_flag(&self) -> bool {
        self.series
            .list()
            .is_ok_and(|list| list._can_fast_explode())
    }

    pub fn reshape(&self, dimensions: &[i64]) -> PolarsResult<Self> {
        let mut size = 1_usize;
        for &dim in dimensions {
            if dim >= 0 {
                size = size.checked_mul(dim as usize).ok_or_else(|| {
                    PolarsError::ShapeMismatch("array dimensions overflow".into())
                })?;
            }
        }
        let dims: Vec<_> = dimensions
            .iter()
            .copied()
            .map(ReshapeDimension::new)
            .collect();
        self.series.reshape_array(&dims).map(Self::new)
    }

    pub fn struct_fields(&self) -> PolarsResult<Vec<String>> {
        Ok(self
            .series
            .struct_()?
            .struct_fields()
            .iter()
            .map(|f| f.name().to_string())
            .collect())
    }

    pub fn struct_unnest(&self) -> PolarsResult<GDSDataFrame> {
        Ok(GDSDataFrame::new(self.series.struct_()?.clone().unnest()))
    }

    pub fn str_json_decode(&self, infer_schema_length: Option<usize>) -> PolarsResult<Self> {
        let values = self.series.str()?.json_decode(None, infer_schema_length)?;
        Ok(Self::new(values.with_name(self.series.name().clone())))
    }

    pub fn str_to_decimal_infer(&self, inference_length: usize) -> PolarsResult<Self> {
        self.series
            .str()?
            .to_decimal_infer(inference_length)
            .map(Self::new)
    }

    pub fn str_to_datetime_infer(
        &self,
        unit: Option<TimeUnit>,
        strict: bool,
        exact: bool,
        ambiguous: &Self,
    ) -> PolarsResult<Self> {
        check_lengths(self.len(), ambiguous.len(), false)?;
        let values = polars::time::chunkedarray::string::infer::to_datetime_with_inferred_tz(
            self.series.str()?,
            unit.unwrap_or(TimeUnit::Microseconds),
            strict,
            exact,
            ambiguous.series.str()?,
        )?;
        Ok(Self::new(values.into_series()))
    }
}
