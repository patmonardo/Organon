//! Series reductions return owned values. Column-wise Frame reductions
//! keep names and types in a one-row DataFrame.
use super::{GDSDataFrame, GDSSeries};
use polars::prelude::{lit, AnyValue, PolarsError, PolarsResult, QuantileMethod};
use polars_ops::prelude::ArgAgg;

fn check_quantile(q: f64) -> PolarsResult<()> {
    if !(0.0..=1.0).contains(&q) {
        return Err(PolarsError::InvalidOperation(
            "quantile must be between 0 and 1".into(),
        ));
    }
    Ok(())
}

impl GDSSeries {
    /// Number of non-null values. Use `len` for the full length.
    pub fn count(&self) -> usize {
        self.len() - self.null_count()
    }

    pub fn n_unique(&self) -> PolarsResult<usize> {
        self.series().n_unique()
    }

    pub fn approx_n_unique(&self) -> PolarsResult<usize> {
        self.series().approx_n_unique().map(|n| n as usize)
    }

    /// With `ignore_nulls = false`, an undecidable result is None.
    pub fn any(&self, ignore_nulls: bool) -> PolarsResult<Option<bool>> {
        let values = self.series().bool()?;
        Ok(if ignore_nulls {
            Some(values.any())
        } else {
            values.any_kleene()
        })
    }

    pub fn all(&self, ignore_nulls: bool) -> PolarsResult<Option<bool>> {
        let values = self.series().bool()?;
        Ok(if ignore_nulls {
            Some(values.all())
        } else {
            values.all_kleene()
        })
    }

    pub fn first(&self, ignore_nulls: bool) -> AnyValue<'static> {
        let s = self.series();
        if ignore_nulls {
            s.first_non_null()
        } else {
            s.first()
        }
        .into_value()
    }

    pub fn last(&self, ignore_nulls: bool) -> AnyValue<'static> {
        let s = self.series();
        if ignore_nulls {
            s.last_non_null()
        } else {
            s.last()
        }
        .into_value()
    }

    pub fn arg_min(&self) -> PolarsResult<Option<usize>> {
        self.check_orderable()?;
        Ok(self.series().arg_min())
    }

    pub fn arg_max(&self) -> PolarsResult<Option<usize>> {
        self.check_orderable()?;
        Ok(self.series().arg_max())
    }

    fn check_orderable(&self) -> PolarsResult<()> {
        if self.dtype().is_object() {
            return Err(PolarsError::InvalidOperation(
                "arg_min and arg_max do not support object columns".into(),
            ));
        }
        Ok(())
    }

    pub fn min(&self) -> PolarsResult<AnyValue<'static>> {
        Ok(self.series().min_reduce()?.into_value())
    }

    pub fn max(&self) -> PolarsResult<AnyValue<'static>> {
        Ok(self.series().max_reduce()?.into_value())
    }

    pub fn sum(&self) -> PolarsResult<AnyValue<'static>> {
        Ok(self.series().sum_reduce()?.into_value())
    }

    pub fn product(&self) -> PolarsResult<AnyValue<'static>> {
        Ok(self.series().product()?.into_value())
    }

    pub fn mean(&self) -> PolarsResult<AnyValue<'static>> {
        Ok(self.series().mean_reduce()?.into_value())
    }

    pub fn median(&self) -> PolarsResult<AnyValue<'static>> {
        Ok(self.series().median_reduce()?.into_value())
    }

    pub fn quantile(
        &self,
        fraction: f64,
        method: QuantileMethod,
    ) -> PolarsResult<AnyValue<'static>> {
        check_quantile(fraction)?;
        Ok(self
            .series()
            .quantile_reduce(fraction, method)?
            .into_value())
    }

    pub fn std(&self, ddof: u8) -> PolarsResult<AnyValue<'static>> {
        Ok(self.series().std_reduce(ddof)?.into_value())
    }

    pub fn var(&self, ddof: u8) -> PolarsResult<AnyValue<'static>> {
        Ok(self.series().var_reduce(ddof)?.into_value())
    }

    pub fn bitwise_and(&self) -> PolarsResult<AnyValue<'static>> {
        Ok(self.series().and_reduce()?.into_value())
    }

    pub fn bitwise_or(&self) -> PolarsResult<AnyValue<'static>> {
        Ok(self.series().or_reduce()?.into_value())
    }

    pub fn bitwise_xor(&self) -> PolarsResult<AnyValue<'static>> {
        Ok(self.series().xor_reduce()?.into_value())
    }
}

impl GDSDataFrame {
    /// Count non-null values separately in each column.
    pub fn count(&self) -> PolarsResult<Self> {
        self.lazy().count().collect_frame()
    }

    pub fn min(&self) -> PolarsResult<Self> {
        self.lazy().min().collect_frame()
    }

    pub fn max(&self) -> PolarsResult<Self> {
        self.lazy().max().collect_frame()
    }

    pub fn sum(&self) -> PolarsResult<Self> {
        self.lazy().sum().collect_frame()
    }

    pub fn mean(&self) -> PolarsResult<Self> {
        self.lazy().mean().collect_frame()
    }

    pub fn median(&self) -> PolarsResult<Self> {
        self.lazy().median().collect_frame()
    }

    pub fn quantile(&self, fraction: f64, method: QuantileMethod) -> PolarsResult<Self> {
        check_quantile(fraction)?;
        self.lazy().quantile(lit(fraction), method).collect_frame()
    }
}
