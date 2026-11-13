//! A DataFrame under a Form: the MetaFrame's own game, with no Corpus and no Language in it.
//!
//! A [`MeaningSchema`] says which attributes a table has and what each may hold; a
//! [`FormedFrame`] is the table that Form defines, and its rows are judged by it. A row is a
//! mark (an attribute to a value), so the Form that judges a Feature's mark judges a row with
//! the same `check`: an attribute the Form does not license, a value outside the atoms or the
//! sort, and two agreeing attributes that disagree, are each refused with their ground. An
//! attribute a row leaves out is underspecified (null), which the Form does not refuse: less
//! said is more general.
//!
//! The verbs are the traditional ones (insert, update, delete, read) and the Form is the
//! arbiter. The appearance is a DataFrame, built from the rows on demand, so everything the
//! DataFrame engine does (join, group, order, distinct) applies to it. When the Form itself is
//! revised ([`FormBuilder`](super::builder::FormBuilder)), [`FormedFrame::propose`] says which
//! rows the newer Form would refuse before it is taken, and [`FormedFrame::adopt`] takes it only
//! if none would be.
//!
//! Limits of this first slice: columns are the Form's attributes in name order (the Form keeps no
//! order); a node attribute is not a column; rows are held as records and the DataFrame is
//! rebuilt from them, so a large table is rebuilt at each read of [`FormedFrame::appearance`].

use std::fmt;

use crate::collections::dataframe::pl::{Column, DataFrame, NamedFrom, PolarsError, Series};
use crate::collections::dataframe::GDSDataFrame;
use crate::collections::dataset::feature::featstruct::{FeatDict, FeatStruct, FeatValue};
use crate::collections::dataset::model::appropriateness::{
    Inappropriate, Meaning, MeaningSchema, SchemaDiff,
};
use crate::collections::dataset::language::taxonomy::TaxonomyError;

/// A row: an attribute to a value (`Text`, `Number`, `Bool`, or `Null` for unsaid).
pub type Row = FeatDict;

/// Why a verb was refused. The table is unchanged.
#[derive(Debug)]
pub enum RowRefusal {
    /// The Form has an attribute that cannot be a column (a node).
    NotAColumn { attribute: String },
    /// The key is not an attribute of the Form, or is a node.
    BadKey { attribute: String },
    /// The Form does not admit the row.
    Inappropriate(Vec<Inappropriate>),
    /// A value that is not a plain cell (a list, a variable, a reentrance, a byte range).
    NotACell { attribute: String },
    /// The row has no value for the key.
    KeyRequired { key: String },
    /// A row with this key is already there.
    Duplicate { key: String, value: String },
    /// No row has this key.
    Missing { key: String, value: String },
    /// The verb needs a key and the table has none.
    NoKey,
    /// A DataFrame column the Form does not know how to read as a cell.
    Dtype { column: String, dtype: String },
    /// A row of the DataFrame taken under the Form is not admitted (by position in the frame).
    AtRow {
        position: usize,
        why: Vec<Inappropriate>,
    },
    /// The newer Form would refuse these rows (by position), so it was not taken.
    FormRefused { rows: Vec<(usize, Vec<Inappropriate>)> },
    Taxonomy(TaxonomyError),
    Polars(PolarsError),
}

impl fmt::Display for RowRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAColumn { attribute } => {
                write!(f, "rows: `{attribute}` is a node, and a node is not a column")
            }
            Self::BadKey { attribute } => {
                write!(f, "rows: `{attribute}` is not a plain attribute of the Form, so it cannot be the key")
            }
            Self::Inappropriate(why) => {
                let why: Vec<String> = why.iter().map(ToString::to_string).collect();
                write!(f, "rows: the Form does not admit the row: {}", why.join("; "))
            }
            Self::NotACell { attribute } => write!(f, "rows: `{attribute}` is not a plain cell"),
            Self::KeyRequired { key } => write!(f, "rows: the row has no value for the key `{key}`"),
            Self::Duplicate { key, value } => write!(f, "rows: a row with {key} = {value} is already there"),
            Self::Missing { key, value } => write!(f, "rows: no row has {key} = {value}"),
            Self::NoKey => write!(f, "rows: the table has no key"),
            Self::Dtype { column, dtype } => {
                write!(f, "rows: column `{column}` holds {dtype}, which is not read as a cell")
            }
            Self::AtRow { position, why } => {
                let why: Vec<String> = why.iter().map(ToString::to_string).collect();
                write!(f, "rows: row {position} is not admitted by the Form: {}", why.join("; "))
            }
            Self::FormRefused { rows } => write!(
                f,
                "rows: the newer Form would refuse {} row(s), the first at position {}",
                rows.len(),
                rows.first().map_or(0, |(position, _)| *position)
            ),
            Self::Taxonomy(error) => write!(f, "rows: {error}"),
            Self::Polars(error) => write!(f, "rows: {error}"),
        }
    }
}

impl std::error::Error for RowRefusal {}

impl From<PolarsError> for RowRefusal {
    fn from(error: PolarsError) -> Self {
        Self::Polars(error)
    }
}

impl From<TaxonomyError> for RowRefusal {
    fn from(error: TaxonomyError) -> Self {
        Self::Taxonomy(error)
    }
}

/// What a newer Form would do to the table as it is.
#[derive(Debug)]
pub struct RowsProposal {
    /// The Form's own change.
    pub diff: SchemaDiff,
    /// The rows (by position) the newer Form would refuse, with why.
    pub refused: Vec<(usize, Vec<Inappropriate>)>,
}

/// A table defined by a Form, its rows judged by it.
#[derive(Debug, Clone)]
pub struct FormedFrame {
    form: MeaningSchema,
    key: Option<String>,
    rows: Vec<Row>,
    /// How this table came to be, in the order it was said (see [`algebra`](super::algebra)).
    trail: Vec<String>,
}

impl FormedFrame {
    /// The empty table a Form defines. `key`, if given, names an attribute that identifies a row.
    pub fn define(form: MeaningSchema, key: Option<&str>) -> Result<Self, RowRefusal> {
        for (attribute, meaning) in form.entries() {
            if matches!(meaning, Meaning::Node(_)) {
                return Err(RowRefusal::NotAColumn {
                    attribute: attribute.clone(),
                });
            }
        }
        if let Some(key) = key {
            match form.entries().get(key) {
                Some(Meaning::Node(_)) | None => {
                    return Err(RowRefusal::BadKey {
                        attribute: key.to_string(),
                    })
                }
                Some(_) => {}
            }
        }
        Ok(Self {
            form,
            key: key.map(str::to_string),
            rows: Vec::new(),
            trail: Vec::new(),
        })
    }

    /// Give the table a name: the first words of how it is told.
    pub fn named(mut self, name: &str) -> Self {
        self.trail = vec![name.to_string()];
        self
    }

    /// The steps that made this table, as said.
    pub fn trail(&self) -> &[String] {
        &self.trail
    }

    /// The table told as a sentence: `parts, keeping stocked, grouped by kind`.
    pub fn sentence(&self) -> String {
        if self.trail.is_empty() {
            "a table".to_string()
        } else {
            self.trail.join(", ")
        }
    }

    pub(crate) fn with_trail(mut self, trail: Vec<String>) -> Self {
        self.trail = trail;
        self
    }

    /// A DataFrame that exists, taken under a Form: every row is judged, and the first refused
    /// refuses the whole. The MetaFrame *of* a DataFrame.
    pub fn over(
        form: MeaningSchema,
        frame: &GDSDataFrame,
        key: Option<&str>,
    ) -> Result<Self, RowRefusal> {
        let mut table = Self::define(form, key)?;
        let df = frame.dataframe();
        for position in 0..df.height() {
            let mut row = Row::new();
            for column in df.columns() {
                let name = column.name().to_string();
                let cell = column.get(position)?;
                row.insert(name.clone(), cell_of(&name, &cell)?);
            }
            table
                .insert(row)
                .map_err(|refusal| match refusal {
                    RowRefusal::Inappropriate(why) => RowRefusal::AtRow { position, why },
                    other => other,
                })?;
        }
        Ok(table)
    }

    pub fn form(&self) -> &MeaningSchema {
        &self.form
    }

    pub fn key(&self) -> Option<&str> {
        self.key.as_deref()
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// The row with this key.
    pub fn read(&self, key: &FeatValue) -> Result<&Row, RowRefusal> {
        let at = self.position_of(key)?;
        Ok(&self.rows[at])
    }

    /// Add a row. It must be admitted by the Form, carry a key if the table has one, and not
    /// repeat a key.
    pub fn insert(&mut self, row: Row) -> Result<(), RowRefusal> {
        let row = unsaid_left_out(row);
        self.judge(&row)?;
        if let Some(key) = &self.key {
            match row.get(key) {
                None | Some(FeatValue::Null) => {
                    return Err(RowRefusal::KeyRequired { key: key.clone() })
                }
                Some(value) => {
                    if self.rows.iter().any(|have| have.get(key) == Some(value)) {
                        return Err(RowRefusal::Duplicate {
                            key: key.clone(),
                            value: show(value),
                        });
                    }
                }
            }
        }
        self.rows.push(row);
        Ok(())
    }

    /// Change the row with this key: `changes` replace what the row says (a `Null` unsays it).
    /// The changed row is judged whole. Returns the row as it was. The key itself cannot change.
    pub fn update(&mut self, key: &FeatValue, changes: Row) -> Result<Row, RowRefusal> {
        let at = self.position_of(key)?;
        let mut changed = self.rows[at].clone();
        for (attribute, value) in changes {
            if Some(&attribute) == self.key.as_ref() && &value != key {
                return Err(RowRefusal::BadKey { attribute });
            }
            changed.insert(attribute, value);
        }
        let changed = unsaid_left_out(changed);
        self.judge(&changed)?;
        Ok(std::mem::replace(&mut self.rows[at], changed))
    }

    /// Remove the row with this key. Returns it.
    pub fn delete(&mut self, key: &FeatValue) -> Result<Row, RowRefusal> {
        let at = self.position_of(key)?;
        Ok(self.rows.remove(at))
    }

    /// What `newer` as the Form would do to the table as it is: the Form's own change, and the
    /// rows it would refuse. Nothing is changed.
    pub fn propose(&self, newer: &MeaningSchema) -> Result<RowsProposal, RowRefusal> {
        Ok(RowsProposal {
            diff: newer.diff(&self.form)?,
            refused: self.refused_by(newer),
        })
    }

    /// Take `newer` as the Form, if it refuses no row. Otherwise the table keeps its Form and
    /// the refusal names the rows.
    pub fn adopt(&mut self, newer: MeaningSchema) -> Result<SchemaDiff, RowRefusal> {
        let diff = newer.diff(&self.form)?;
        let refused = self.refused_by(&newer);
        if !refused.is_empty() {
            return Err(RowRefusal::FormRefused { rows: refused });
        }
        // The newer Form must still be a table (no node) with the same key.
        Self::define(newer.clone(), self.key.as_deref())?;
        self.form = newer;
        Ok(diff)
    }

    /// The table as a DataFrame: a column for each attribute of the Form, typed by what it may
    /// hold (a string for atoms and sorts, an integer for a number, a boolean for a flag).
    pub fn appearance(&self) -> Result<GDSDataFrame, RowRefusal> {
        let mut columns: Vec<Column> = Vec::new();
        for (attribute, meaning) in self.form.entries() {
            let cells = self.rows.iter().map(|row| row.get(attribute));
            let column: Column = match meaning {
                Meaning::Number => Series::new(
                    attribute.as_str().into(),
                    cells
                        .map(|cell| match cell {
                            Some(FeatValue::Number(n)) => Some(*n),
                            _ => None,
                        })
                        .collect::<Vec<Option<i64>>>(),
                )
                .into(),
                Meaning::Flag => Series::new(
                    attribute.as_str().into(),
                    cells
                        .map(|cell| match cell {
                            Some(FeatValue::Bool(b)) => Some(*b),
                            _ => None,
                        })
                        .collect::<Vec<Option<bool>>>(),
                )
                .into(),
                _ => Series::new(
                    attribute.as_str().into(),
                    cells
                        .map(|cell| match cell {
                            Some(FeatValue::Text(t)) => Some(t.clone()),
                            _ => None,
                        })
                        .collect::<Vec<Option<String>>>(),
                )
                .into(),
            };
            columns.push(column);
        }
        Ok(GDSDataFrame::new(DataFrame::new(self.rows.len(), columns)?))
    }

    fn judge(&self, row: &Row) -> Result<(), RowRefusal> {
        judge(&self.form, row)
    }

    fn refused_by(&self, form: &MeaningSchema) -> Vec<(usize, Vec<Inappropriate>)> {
        self.rows
            .iter()
            .enumerate()
            .filter_map(|(position, row)| match judge(form, row) {
                Ok(()) => None,
                Err(RowRefusal::Inappropriate(why)) => Some((position, why)),
                Err(_) => None,
            })
            .collect()
    }

    fn position_of(&self, key: &FeatValue) -> Result<usize, RowRefusal> {
        let Some(name) = &self.key else {
            return Err(RowRefusal::NoKey);
        };
        self.rows
            .iter()
            .position(|row| row.get(name) == Some(key))
            .ok_or_else(|| RowRefusal::Missing {
                key: name.clone(),
                value: show(key),
            })
    }
}

fn judge(form: &MeaningSchema, row: &Row) -> Result<(), RowRefusal> {
    for (attribute, value) in row {
        match value {
            FeatValue::Text(_) | FeatValue::Number(_) | FeatValue::Bool(_) | FeatValue::Null => {}
            _ => {
                return Err(RowRefusal::NotACell {
                    attribute: attribute.clone(),
                })
            }
        }
    }
    let why = form.check(&FeatStruct::Dict(row.clone()));
    if why.is_empty() {
        Ok(())
    } else {
        Err(RowRefusal::Inappropriate(why))
    }
}

/// A cell that says nothing (`Null`) is the same as no cell: a row records only what it says.
fn unsaid_left_out(mut row: Row) -> Row {
    row.retain(|_, value| *value != FeatValue::Null);
    row
}

fn show(value: &FeatValue) -> String {
    match value {
        FeatValue::Text(text) => text.clone(),
        FeatValue::Number(number) => number.to_string(),
        FeatValue::Bool(flag) => flag.to_string(),
        other => format!("{other:?}"),
    }
}

fn cell_of(
    column: &str,
    cell: &crate::collections::dataframe::pl::AnyValue<'_>,
) -> Result<FeatValue, RowRefusal> {
    use crate::collections::dataframe::pl::AnyValue;
    Ok(match cell {
        AnyValue::Null => FeatValue::Null,
        AnyValue::String(text) => FeatValue::Text((*text).to_string()),
        AnyValue::StringOwned(text) => FeatValue::Text(text.to_string()),
        AnyValue::Boolean(flag) => FeatValue::Bool(*flag),
        AnyValue::Int64(n) => FeatValue::Number(*n),
        AnyValue::Int32(n) => FeatValue::Number(i64::from(*n)),
        AnyValue::UInt32(n) => FeatValue::Number(i64::from(*n)),
        other => {
            return Err(RowRefusal::Dtype {
                column: column.to_string(),
                dtype: other.dtype().to_string(),
            })
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataset::model::builder::FormBuilder;

    fn s(text: &str) -> String {
        text.to_string()
    }

    fn parts_form() -> MeaningSchema {
        let mut builder = FormBuilder::new();
        builder.root_sort("part").unwrap();
        for (sort, under) in [
            ("hardware", "part"),
            ("electronic", "part"),
            ("fastener", "hardware"),
            ("bolt", "fastener"),
            ("resistor", "electronic"),
        ] {
            builder.sort_under(sort, under).unwrap();
        }
        builder.license_sort("kind", "part").unwrap();
        builder.license_atoms("material", ["steel", "brass", "copper"]).unwrap();
        builder.license_number("sku").unwrap();
        builder.license_number("qty").unwrap();
        builder.license_flag("stocked").unwrap();
        builder.build().unwrap()
    }

    fn row(sku: i64, kind: &str, material: &str, qty: i64) -> Row {
        Row::from([
            (s("sku"), FeatValue::Number(sku)),
            (s("kind"), FeatValue::text(kind)),
            (s("material"), FeatValue::text(material)),
            (s("qty"), FeatValue::Number(qty)),
        ])
    }

    fn table() -> FormedFrame {
        FormedFrame::define(parts_form(), Some("sku")).unwrap()
    }

    #[test]
    fn the_form_defines_a_typed_empty_table() {
        let frame = table().appearance().unwrap();
        assert_eq!(frame.height(), 0);
        let names: Vec<String> = frame.dataframe().get_column_names().iter().map(|n| n.to_string()).collect();
        assert_eq!(names, ["kind", "material", "qty", "sku", "stocked"]);
        let dtypes: Vec<String> = frame.dataframe().dtypes().iter().map(|d| d.to_string()).collect();
        assert_eq!(dtypes, ["str", "str", "i64", "i64", "bool"]);
    }

    #[test]
    fn the_form_judges_a_row_and_the_ground_is_given() {
        let mut parts = table();
        parts.insert(row(1, "bolt", "steel", 40)).unwrap();
        // a kind the hierarchy lacks, a material outside the atoms, an attribute not licensed
        for (bad, expect) in [
            (row(2, "gizmo", "steel", 1), "cannot hold `gizmo`"),
            (row(3, "bolt", "wood", 1), "cannot hold `wood`"),
        ] {
            let refusal = parts.insert(bad).unwrap_err().to_string();
            assert!(refusal.contains(expect), "{refusal}");
        }
        let mut colored = row(4, "bolt", "steel", 1);
        colored.insert(s("color"), FeatValue::text("red"));
        let refusal = parts.insert(colored).unwrap_err().to_string();
        assert!(refusal.contains("`color` is not licensed"), "{refusal}");
        assert_eq!(parts.len(), 1, "refused rows leave the table as it was");
    }

    #[test]
    fn a_sort_admits_any_sort_below_it_and_a_key_is_required_and_unique() {
        let mut parts = table();
        parts.insert(row(1, "bolt", "steel", 1)).unwrap(); // bolt is below part
        parts.insert(row(2, "hardware", "brass", 1)).unwrap();
        assert!(matches!(
            parts.insert(row(1, "bolt", "steel", 9)),
            Err(RowRefusal::Duplicate { .. })
        ));
        let mut keyless = row(9, "bolt", "steel", 1);
        keyless.remove("sku");
        assert!(matches!(parts.insert(keyless), Err(RowRefusal::KeyRequired { .. })));
    }

    #[test]
    fn update_judges_the_changed_row_whole_and_delete_returns_the_row() {
        let mut parts = table();
        parts.insert(row(1, "bolt", "steel", 40)).unwrap();
        let before = parts
            .update(&FeatValue::Number(1), Row::from([(s("qty"), FeatValue::Number(35))]))
            .unwrap();
        assert_eq!(before.get("qty"), Some(&FeatValue::Number(40)));
        assert_eq!(parts.read(&FeatValue::Number(1)).unwrap().get("qty"), Some(&FeatValue::Number(35)));

        let refused = parts
            .update(&FeatValue::Number(1), Row::from([(s("material"), FeatValue::text("wood"))]))
            .unwrap_err();
        assert!(matches!(refused, RowRefusal::Inappropriate(_)));
        assert_eq!(
            parts.read(&FeatValue::Number(1)).unwrap().get("material"),
            Some(&FeatValue::text("steel")),
            "a refused update changes nothing"
        );
        assert!(matches!(
            parts.update(&FeatValue::Number(1), Row::from([(s("sku"), FeatValue::Number(2))])),
            Err(RowRefusal::BadKey { .. })
        ));
        let gone = parts.delete(&FeatValue::Number(1)).unwrap();
        assert_eq!(gone.get("kind"), Some(&FeatValue::text("bolt")));
        assert!(matches!(parts.delete(&FeatValue::Number(1)), Err(RowRefusal::Missing { .. })));
    }

    #[test]
    fn what_a_row_leaves_out_is_unsaid_and_appears_as_null() {
        let mut parts = table();
        parts
            .insert(Row::from([(s("sku"), FeatValue::Number(7)), (s("kind"), FeatValue::text("part"))]))
            .unwrap();
        let frame = parts.appearance().unwrap();
        assert_eq!(frame.height(), 1);
        assert_eq!(frame.dataframe().column("qty").unwrap().null_count(), 1);
    }

    #[test]
    fn a_dataframe_that_exists_is_taken_under_a_form_row_by_row() {
        let mut parts = table();
        parts.insert(row(1, "bolt", "steel", 40)).unwrap();
        parts.insert(row(2, "resistor", "copper", 500)).unwrap();
        let frame = parts.appearance().unwrap();

        let again = FormedFrame::over(parts_form(), &frame, Some("sku")).unwrap();
        assert_eq!(again.rows(), parts.rows());

        // under a Form that has no `resistor`, the second row is refused, by position
        let mut narrower = FormBuilder::revising(parts_form());
        narrower.drop_sort("resistor").unwrap();
        let refusal = FormedFrame::over(narrower.build().unwrap(), &frame, Some("sku")).unwrap_err();
        match refusal {
            RowRefusal::AtRow { position, .. } => assert_eq!(position, 1),
            other => panic!("{other}"),
        }
    }

    #[test]
    fn a_revised_form_names_the_rows_it_would_refuse_and_is_not_taken_then() {
        let mut parts = table();
        parts.insert(row(1, "bolt", "steel", 40)).unwrap();
        parts.insert(row(2, "resistor", "copper", 500)).unwrap();

        let mut revision = FormBuilder::revising(parts.form().clone());
        revision.sort_under("capacitor", "electronic").unwrap();
        let widened = parts.propose(&revision.build().unwrap()).unwrap();
        assert!(widened.refused.is_empty());

        let mut narrower = FormBuilder::revising(parts.form().clone());
        narrower.drop_sort("resistor").unwrap();
        let proposal = parts.propose(&narrower.build().unwrap()).unwrap();
        assert_eq!(proposal.refused.len(), 1);
        assert_eq!(proposal.refused[0].0, 1);
        let refusal = parts.adopt(narrower.build().unwrap()).unwrap_err();
        assert!(matches!(refusal, RowRefusal::FormRefused { .. }));
        assert!(parts.form().taxonomy().unwrap().contains("resistor"), "the Form was not taken");

        parts.adopt(revision.build().unwrap()).unwrap();
        assert!(parts.form().taxonomy().unwrap().contains("capacitor"));
    }

    #[test]
    fn a_form_with_a_node_is_not_a_table_yet() {
        let form = MeaningSchema::new().node("agr", MeaningSchema::new().number("num"));
        assert!(matches!(FormedFrame::define(form, None), Err(RowRefusal::NotAColumn { .. })));
        assert!(matches!(
            FormedFrame::define(MeaningSchema::new().number("a"), Some("b")),
            Err(RowRefusal::BadKey { .. })
        ));
    }
}
