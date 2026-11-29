//! Making frames and reading them back, the one way.
//!
//! Every Concept driver ([`ConceptDriver`](super::frame::ConceptDriver)) builds DataFrames from its own objects and rebuilds its objects from DataFrames.
//! This module is the plumbing both directions share, so that they all fail the same way and say the same thing:
//!
//! - [`Table`] builds a frame from typed columns, declaratively, and refuses columns of different lengths;
//! - [`Rows`] reads a frame back through typed accessors, and refuses a null where a value is required, naming the Concept, the frame, the column
//!   and the row.
//!
//! The rule for errors (the same in every driver): a [`FrameError::Schema`] is a fault of *shape* (a column missing, of another dtype, null where a value
//! is required); a [`FrameError::Refused`] is a fault of *content* (the shape is right, but what it says the Concept does not allow: positions out of
//! order, a name given twice, a reference to something that is not there, a fingerprint that no longer matches).

use crate::collections::dataframe::pl::{Column, DataFrame, NamedFrom, Series};
use crate::collections::dataframe::GDSDataFrame;
use crate::collections::dataset::base_frame::BaseFrame;
use crate::collections::dataset::core::frame::FrameError;

/// A frame under construction: typed columns, all of one length.
#[derive(Debug, Default)]
pub struct Table {
    concept: String,
    columns: Vec<Column>,
    height: Option<usize>,
    uneven: Option<String>,
}

impl Table {
    /// A table for `concept`'s frame (the Concept's name is only for the error).
    pub fn new(concept: &str) -> Self {
        Self {
            concept: concept.to_string(),
            ..Self::default()
        }
    }

    /// Set the row count explicitly, including tables with no columns.
    pub(crate) fn with_height(mut self, height: usize) -> Self {
        debug_assert!(self.columns.is_empty());
        self.height = Some(height);
        self
    }

    fn add(mut self, name: &str, length: usize, column: Column) -> Self {
        match self.height {
            None => self.height = Some(length),
            Some(height) if height != length && self.uneven.is_none() => {
                self.uneven = Some(format!("column `{name}` has {length} rows but the table has {height}"));
            }
            Some(_) => {}
        }
        self.columns.push(column);
        self
    }

    /// A text column with no nulls.
    pub fn text<I, S>(self, name: &str, values: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let values: Vec<String> = values.into_iter().map(Into::into).collect();
        let length = values.len();
        self.add(name, length, Series::new(name.into(), values).into())
    }

    /// A text column, null where `None`.
    pub fn opt_text(self, name: &str, values: Vec<Option<String>>) -> Self {
        let length = values.len();
        self.add(name, length, Series::new(name.into(), values).into())
    }

    /// A `u64` column with no nulls.
    pub fn u32(self, name: &str, values: Vec<u32>) -> Self {
        let length = values.len();
        self.add(name, length, Series::new(name.into(), values).into())
    }

    pub fn u64(self, name: &str, values: Vec<u64>) -> Self {
        let length = values.len();
        self.add(name, length, Series::new(name.into(), values).into())
    }

    /// A `u64` column, null where `None`.
    pub fn opt_u64(self, name: &str, values: Vec<Option<u64>>) -> Self {
        let length = values.len();
        self.add(name, length, Series::new(name.into(), values).into())
    }

    /// An `i64` column, null where `None`.
    pub fn opt_i64(self, name: &str, values: Vec<Option<i64>>) -> Self {
        let length = values.len();
        self.add(name, length, Series::new(name.into(), values).into())
    }

    /// An `f64` column, null where `None`.
    pub fn opt_f64(self, name: &str, values: Vec<Option<f64>>) -> Self {
        let length = values.len();
        self.add(name, length, Series::new(name.into(), values).into())
    }

    /// A boolean column with no nulls.
    pub fn bool(self, name: &str, values: Vec<bool>) -> Self {
        let length = values.len();
        self.add(name, length, Series::new(name.into(), values).into())
    }

    /// A boolean column, null where `None`.
    pub fn opt_bool(self, name: &str, values: Vec<Option<bool>>) -> Self {
        let length = values.len();
        self.add(name, length, Series::new(name.into(), values).into())
    }

    /// The column `0, 1, 2, ...` of `count` positions: how a Concept whose order matters says so.
    pub fn positions(self, name: &str, count: usize) -> Self {
        self.u64(name, (0..count as u64).collect())
    }

    /// A binary column of one row.
    pub fn bytes(self, name: &str, value: &[u8]) -> Self {
        self.add(name, 1, Series::new(name.into(), vec![value]).into())
    }

    /// The frame. Refused if the columns are not all of one length. A table with no columns is an empty frame.
    pub fn build(self) -> Result<GDSDataFrame, FrameError> {
        if let Some(ground) = self.uneven {
            return Err(FrameError::refused(&self.concept, ground));
        }
        let frame = DataFrame::new(self.height.unwrap_or(0), self.columns)?;
        Ok(GDSDataFrame::new(frame))
    }

    /// Build a named Object Frame's appearance as a BaseFrame.
    pub fn build_base(self) -> Result<BaseFrame, FrameError> {
        self.build().map(BaseFrame::of)
    }
}

/// A frame read back: typed accessors that refuse a null where a value is required, and say where.
#[derive(Debug, Clone, Copy)]
pub struct Rows<'a> {
    concept: &'a str,
    name: &'a str,
    frame: &'a GDSDataFrame,
}

impl<'a> Rows<'a> {
    /// `frame`, which is `concept`'s frame called `name`.
    pub fn of(concept: &'a str, name: &'a str, frame: &'a GDSDataFrame) -> Self {
        Self {
            concept,
            name,
            frame,
        }
    }

    /// Read the Node appearance of a BaseFrame.
    pub fn of_base(concept: &'a str, name: &'a str, base: &'a BaseFrame) -> Self {
        Self::of(concept, name, base.dataframe())
    }

    pub fn len(&self) -> usize {
        self.frame.row_count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn frame(&self) -> &'a GDSDataFrame {
        self.frame
    }

    fn null(&self, column: &str, row: usize) -> FrameError {
        FrameError::Schema {
            concept: self.concept.to_string(),
            frame: self.name.to_string(),
            ground: format!("column `{column}` is null in row {row}"),
        }
    }

    fn required<T>(&self, column: &str, values: Vec<Option<T>>) -> Result<Vec<T>, FrameError> {
        values
            .into_iter()
            .enumerate()
            .map(|(row, value)| value.ok_or_else(|| self.null(column, row)))
            .collect()
    }

    /// A text column, no null allowed.
    pub fn text(&self, column: &str) -> Result<Vec<String>, FrameError> {
        self.required(column, self.opt_text(column)?)
    }

    pub fn opt_text(&self, column: &str) -> Result<Vec<Option<String>>, FrameError> {
        crate::collections::dataset::core::frame::strings(self.frame, column)
    }

    pub fn u64(&self, column: &str) -> Result<Vec<u64>, FrameError> {
        self.required(column, self.opt_u64(column)?)
    }

    pub fn opt_u64(&self, column: &str) -> Result<Vec<Option<u64>>, FrameError> {
        crate::collections::dataset::core::frame::u64s(self.frame, column)
    }

    pub fn opt_i64(&self, column: &str) -> Result<Vec<Option<i64>>, FrameError> {
        crate::collections::dataset::core::frame::i64s(self.frame, column)
    }

    pub fn opt_f64(&self, column: &str) -> Result<Vec<Option<f64>>, FrameError> {
        Ok(self.frame.get_column(column)?.f64()?.into_iter().collect())
    }

    pub fn bool(&self, column: &str) -> Result<Vec<bool>, FrameError> {
        self.required(column, self.opt_bool(column)?)
    }

    pub fn opt_bool(&self, column: &str) -> Result<Vec<Option<bool>>, FrameError> {
        crate::collections::dataset::core::frame::bools(self.frame, column)
    }

    /// Two text columns read together, row by row.
    pub fn text_pairs(&self, left: &str, right: &str) -> Result<Vec<(String, String)>, FrameError> {
        Ok(self.text(left)?.into_iter().zip(self.text(right)?).collect())
    }

    /// The frame has exactly one row (a Concept's header).
    pub fn one(&self) -> Result<(), FrameError> {
        if self.len() == 1 {
            Ok(())
        } else {
            Err(FrameError::refused(
                self.concept,
                format!("`{}` has {} rows, not one", self.name, self.len()),
            ))
        }
    }

    /// `column` holds `0, 1, 2, ...` in row order: a Concept whose order matters keeps it, and a frame that lost it is refused.
    pub fn in_order(&self, column: &str) -> Result<(), FrameError> {
        for (row, position) in self.u64(column)?.into_iter().enumerate() {
            if position != row as u64 {
                return Err(FrameError::refused(
                    self.concept,
                    format!("`{}` row {row} is {column} {position}: not in order from 0", self.name),
                ));
            }
        }
        Ok(())
    }

    /// The values of the text column `column` are all different.
    pub fn distinct(&self, column: &str) -> Result<Vec<String>, FrameError> {
        let values = self.text(column)?;
        let mut seen = std::collections::BTreeSet::new();
        for value in &values {
            if !seen.insert(value.as_str()) {
                return Err(FrameError::refused(
                    self.concept,
                    format!("`{value}` is given twice in `{}`", self.name),
                ));
            }
        }
        Ok(values)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame() -> GDSDataFrame {
        Table::new("demo")
            .positions("position", 3)
            .text("name", ["a", "b", "c"])
            .opt_text("note", vec![Some("x".to_string()), None, Some("z".to_string())])
            .bool("ok", vec![true, false, true])
            .build()
            .expect("table")
    }

    #[test]
    fn a_table_is_built_from_typed_columns_and_read_back_through_rows() {
        let frame = frame();
        let rows = Rows::of("demo", "t", &frame);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows.text("name").unwrap(), ["a", "b", "c"]);
        assert_eq!(rows.opt_text("note").unwrap(), [Some("x".to_string()), None, Some("z".to_string())]);
        assert_eq!(rows.bool("ok").unwrap(), [true, false, true]);
        rows.in_order("position").unwrap();
        assert_eq!(rows.distinct("name").unwrap().len(), 3);
        assert!(Table::new("demo").build().unwrap().row_count() == 0, "no columns is an empty frame");
    }

    #[test]
    fn a_null_where_a_value_is_required_is_a_schema_fault_that_says_where() {
        let frame = frame();
        match Rows::of("demo", "t", &frame).text("note") {
            Err(FrameError::Schema { concept, frame, ground }) => {
                assert_eq!((concept.as_str(), frame.as_str()), ("demo", "t"));
                assert_eq!(ground, "column `note` is null in row 1");
            }
            other => panic!("expected a schema fault, got {other:?}"),
        }
    }

    #[test]
    fn uneven_columns_positions_out_of_order_duplicates_and_a_header_of_two_rows_are_refused() {
        let uneven = Table::new("demo").text("a", ["x", "y"]).text("b", ["z"]).build();
        assert!(matches!(uneven, Err(FrameError::Refused { ground, .. }) if ground.contains("has 1 rows but the table has 2")));

        let shifted = Table::new("demo").u64("position", vec![1, 0]).build().unwrap();
        assert!(Rows::of("demo", "t", &shifted).in_order("position").unwrap_err().ground().contains("not in order from 0"));

        let twice = Table::new("demo").text("name", ["a", "a"]).build().unwrap();
        assert!(Rows::of("demo", "t", &twice).distinct("name").unwrap_err().ground().contains("`a` is given twice"));

        assert!(Rows::of("demo", "t", &twice).one().unwrap_err().ground().contains("2 rows, not one"));
    }
}
