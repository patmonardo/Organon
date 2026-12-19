//! Comparisons produce a Boolean Series. Equality of two complete Series
//! is a separate question, answered by `equals`.
use super::{series::check_lengths, GDSSeries};
use polars::prelude::{ChunkCompareEq, ChunkCompareIneq, IntoSeries, PolarsResult};

impl GDSSeries {
    pub fn eq(&self, rhs: impl Into<Self>) -> PolarsResult<Self> {
        Ok(Self::new(
            self.series().equal(rhs.into().series())?.into_series(),
        ))
    }

    pub fn neq(&self, rhs: impl Into<Self>) -> PolarsResult<Self> {
        Ok(Self::new(
            self.series().not_equal(rhs.into().series())?.into_series(),
        ))
    }

    /// Like `eq`, with two missing values considered equal.
    pub fn eq_missing(&self, rhs: impl Into<Self>) -> PolarsResult<Self> {
        Ok(Self::new(
            self.series()
                .equal_missing(rhs.into().series())?
                .into_series(),
        ))
    }

    pub fn neq_missing(&self, rhs: impl Into<Self>) -> PolarsResult<Self> {
        Ok(Self::new(
            self.series()
                .not_equal_missing(rhs.into().series())?
                .into_series(),
        ))
    }

    pub fn gt(&self, rhs: impl Into<Self>) -> PolarsResult<Self> {
        Ok(Self::new(
            self.series().gt(rhs.into().series())?.into_series(),
        ))
    }

    pub fn gt_eq(&self, rhs: impl Into<Self>) -> PolarsResult<Self> {
        Ok(Self::new(
            self.series().gt_eq(rhs.into().series())?.into_series(),
        ))
    }

    pub fn lt(&self, rhs: impl Into<Self>) -> PolarsResult<Self> {
        Ok(Self::new(
            self.series().lt(rhs.into().series())?.into_series(),
        ))
    }

    pub fn lt_eq(&self, rhs: impl Into<Self>) -> PolarsResult<Self> {
        Ok(Self::new(
            self.series().lt_eq(rhs.into().series())?.into_series(),
        ))
    }

    pub fn is_null(&self) -> Self {
        Self::new(self.series().is_null().into_series())
    }

    pub fn is_not_null(&self) -> Self {
        Self::new(self.series().is_not_null().into_series())
    }

    pub fn and(&self, rhs: &Self) -> PolarsResult<Self> {
        check_lengths(self.len(), rhs.len(), true)?;
        Ok(Self::new(
            (self.series().bool()? & rhs.series().bool()?).into_series(),
        ))
    }

    pub fn or(&self, rhs: &Self) -> PolarsResult<Self> {
        check_lengths(self.len(), rhs.len(), true)?;
        Ok(Self::new(
            (self.series().bool()? | rhs.series().bool()?).into_series(),
        ))
    }

    /// Exclusive or is unknown whenever either Boolean is missing.
    pub fn xor(&self, rhs: &Self) -> PolarsResult<Self> {
        check_lengths(self.len(), rhs.len(), true)?;
        Ok(Self::new(
            (self.series().bool()? ^ rhs.series().bool()?).into_series(),
        ))
    }

    pub fn not(&self) -> PolarsResult<Self> {
        Ok(Self::new((!self.series().bool()?).into_series()))
    }
}
