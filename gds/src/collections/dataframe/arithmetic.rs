//! Eager arithmetic from `polars-python/src/{dataframe/general,series/arithmetic}.rs`.
//! A Series is a column operand. A Frame is a positional set of column pairs.
//! Rust scalar types select the operand dtype without a separate method per type.

use super::{series::check_lengths, GDSDataFrame, GDSSeries};
use polars::prelude::{AnyValue, Column, DataFrame, NamedFrom, PolarsError, PolarsResult, Series};
use polars::series::arithmetic::coerce_lhs_rhs;
use polars_ops::prelude::floor_div_series;

fn floor_div(left: &Series, right: &Series) -> PolarsResult<Series> {
    let (left, right) = coerce_lhs_rhs(left, right)?;
    // The physical kernel requires matching dtypes.
    if left.dtype() != right.dtype() {
        return Err(PolarsError::InvalidOperation(
            "floor division requires compatible dtypes".into(),
        ));
    }
    floor_div_series(&left, &right)
}

impl GDSSeries {
    pub fn floordiv(&self, rhs: impl Into<Self>) -> PolarsResult<Self> {
        let rhs = rhs.into();
        check_lengths(self.len(), rhs.len(), true)?;
        floor_div(self.series(), rhs.series()).map(Self::new)
    }
}

impl GDSDataFrame {
    /// Access a Series by name without leaving the DataFrame client.
    pub fn column(&self, name: &str) -> PolarsResult<GDSSeries> {
        self.get_column(name).map(GDSSeries::new)
    }

    // The engine's binary_aligned is private in 0.55.2. Its unmatched
    // column loop also uses height as the stopping index. Align by width
    // here for unequal widths and for the floor division kernel.
    fn aligned(
        &self,
        rhs: &Self,
        op: impl Fn(&Series, &Series) -> PolarsResult<Series>,
    ) -> PolarsResult<Self> {
        let height = self.height().max(rhs.height());
        let width = self.width().max(rhs.width());
        let extend = |s: &Series| {
            if s.len() == height {
                Ok(s.clone())
            } else {
                s.extend_constant(AnyValue::Null, height - s.len())
            }
        };
        let mut columns = Vec::with_capacity(width);
        for i in 0..width {
            let value = match (
                self.dataframe().select_at_idx(i),
                rhs.dataframe().select_at_idx(i),
            ) {
                (Some(a), Some(b)) => {
                    let a = extend(a.as_materialized_series())?;
                    let b = extend(b.as_materialized_series())?;
                    op(&a, &b)?
                }
                (Some(c), None) | (None, Some(c)) => {
                    Series::full_null(c.name().clone(), height, c.dtype())
                }
                (None, None) => unreachable!(),
            };
            columns.push(Column::from(value));
        }
        DataFrame::new(height, columns).map(Self::new)
    }

    pub fn floordiv_df(&self, rhs: &Self) -> PolarsResult<Self> {
        self.aligned(rhs, floor_div)
    }

    pub fn floordiv(&self, rhs: impl Into<GDSSeries>) -> PolarsResult<Self> {
        let rhs = rhs.into();
        check_lengths(self.height(), rhs.len(), false)?;
        let columns = self
            .dataframe()
            .columns()
            .iter()
            .map(|c| floor_div(c.as_materialized_series(), rhs.series()).map(Column::from))
            .collect::<PolarsResult<_>>()?;
        DataFrame::new(self.height(), columns).map(Self::new)
    }
}

macro_rules! arithmetic {
    ($method:ident, $paired:ident, $trait:ident, $op:tt) => {
        impl GDSSeries {
            pub fn $method(&self, rhs: impl Into<Self>) -> PolarsResult<Self> {
                (self.series() $op rhs.into().series()).map(Self::new)
            }
        }

        impl GDSDataFrame {
            /// Apply a scalar or a Series to each column.
            pub fn $method(&self, rhs: impl Into<GDSSeries>) -> PolarsResult<Self> {
                let rhs = rhs.into();
                // Polars fixes the output height to that of the frame.
                check_lengths(self.height(), rhs.len(), false)?;
                (self.dataframe() $op rhs.series()).map(Self::new)
            }

            /// Pair columns by position. Unmatched cells are null.
            pub fn $paired(&self, rhs: &Self) -> PolarsResult<Self> {
                if self.width() != rhs.width() || self.width() == 0 {
                    return self.aligned(rhs, |a, b| a $op b);
                }
                (self.dataframe() $op rhs.dataframe()).map(Self::new)
            }
        }

        impl<T: Into<GDSSeries>> std::ops::$trait<T> for &GDSSeries {
            type Output = PolarsResult<GDSSeries>;
            fn $method(self, rhs: T) -> Self::Output {
                GDSSeries::$method(self, rhs)
            }
        }

        impl<T: Into<GDSSeries>> std::ops::$trait<T> for &GDSDataFrame {
            type Output = PolarsResult<GDSDataFrame>;
            fn $method(self, rhs: T) -> Self::Output {
                GDSDataFrame::$method(self, rhs)
            }
        }

        impl std::ops::$trait<&GDSDataFrame> for &GDSDataFrame {
            type Output = PolarsResult<GDSDataFrame>;
            fn $method(self, rhs: &GDSDataFrame) -> Self::Output {
                self.$paired(rhs)
            }
        }
    };
}

arithmetic!(add, add_df, Add, +);
arithmetic!(sub, sub_df, Sub, -);
arithmetic!(mul, mul_df, Mul, *);
arithmetic!(div, div_df, Div, /);
arithmetic!(rem, rem_df, Rem, %);

macro_rules! scalar_left {
    ($ty:ty, $trait:ident, $method:ident) => {
        impl std::ops::$trait<&GDSSeries> for $ty {
            type Output = PolarsResult<GDSSeries>;
            fn $method(self, rhs: &GDSSeries) -> Self::Output {
                GDSSeries::from(rhs.name(), &[self][..]).$method(rhs)
            }
        }
    };
}

macro_rules! scalars {
    ($($ty:ty),*) => {$(
        impl From<$ty> for GDSSeries {
            fn from(value: $ty) -> Self {
                Self::new(Series::new("literal".into(), &[value][..]))
            }
        }
        scalar_left!($ty, Add, add);
        scalar_left!($ty, Sub, sub);
        scalar_left!($ty, Mul, mul);
        scalar_left!($ty, Div, div);
        scalar_left!($ty, Rem, rem);
    )*};
}

scalars!(i8, i16, i32, i64, i128, u8, u16, u32, u64, u128, f32, f64);
