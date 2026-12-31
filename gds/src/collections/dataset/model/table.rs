//! A Model table keeps the rows admitted by a Form in observation order.
//! A key, when declared, identifies one row across edits. Unsaid values
//! remain open. A determination inferred by agreement is never written
//! back as an observation.
//!
//! [`ModelTable::propose`] reports which rows a revised Form would refuse.
//! [`ModelTable::adopt`] keeps both the Form and rows intact on refusal.
//! [`ModelTable::appearance`] builds a typed BaseFrame on demand.

use crate::collections::dataset::base_frame::BaseFrame;
use crate::collections::dataset::core::table::Table;
use std::collections::HashMap;
use std::fmt;

use crate::collections::dataframe::pl::PolarsError;
use crate::collections::dataset::core::frame::FrameError;
use crate::collections::dataset::core::taxonomy::TaxonomyError;
use crate::collections::dataset::feature::featstruct::{FeatDict, FeatStruct, FeatValue};
use crate::collections::dataset::model::{
    Inappropriate, Meaning, MeaningSchema, SchemaDiff, SchemaIssue,
};

/// A row: an attribute to a value (`Text`, `Number`, `Bool`, or `Null` for unsaid).
pub type Row = FeatDict;

/// Why a table operation was refused. The table is unchanged.
#[derive(Debug)]
pub enum RowRefusal {
    /// The proposed Form cannot judge rows.
    InvalidForm(Vec<SchemaIssue>),
    /// The Form has an attribute that cannot be a column (a node).
    NotAColumn {
        attribute: String,
    },
    /// The key is not an attribute of the Form, or is a node.
    BadKey {
        attribute: String,
    },
    /// The Form does not admit the row.
    Inappropriate(Vec<Inappropriate>),
    /// A value that is not a plain cell (a list, a variable, a reentrance, a byte range).
    NotACell {
        attribute: String,
    },
    /// The row has no value for the key.
    KeyRequired {
        key: String,
    },
    /// A row with this key is already there.
    Duplicate {
        key: String,
        value: String,
    },
    /// No row has this key.
    Missing {
        key: String,
        value: String,
    },
    /// The operation needs a key and the table has none.
    NoKey,
    /// A DataFrame column the Form does not know how to read as a cell.
    Dtype {
        column: String,
        dtype: String,
    },
    /// A row of the DataFrame taken under the Form is not admitted (by position in the frame).
    AtRow {
        position: usize,
        why: Vec<Inappropriate>,
    },
    /// The newer Form would refuse these rows (by position), so it was not taken.
    FormRefused {
        rows: Vec<(usize, Vec<Inappropriate>)>,
    },
    Taxonomy(TaxonomyError),
    Polars(PolarsError),
    Frame(FrameError),
}

impl fmt::Display for RowRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidForm(issues) => write!(f, "invalid table Form: {issues:?}"),
            Self::NotAColumn { attribute } => {
                write!(
                    f,
                    "rows: `{attribute}` is a node, and a node is not a column"
                )
            }
            Self::BadKey { attribute } => {
                write!(f, "rows: `{attribute}` is not a plain attribute of the Form, so it cannot be the key")
            }
            Self::Inappropriate(why) => {
                let why: Vec<String> = why.iter().map(ToString::to_string).collect();
                write!(
                    f,
                    "rows: the Form does not admit the row: {}",
                    why.join("; ")
                )
            }
            Self::NotACell { attribute } => write!(f, "rows: `{attribute}` is not a plain cell"),
            Self::KeyRequired { key } => {
                write!(f, "rows: the row has no value for the key `{key}`")
            }
            Self::Duplicate { key, value } => {
                write!(f, "rows: a row with {key} = {value} is already there")
            }
            Self::Missing { key, value } => write!(f, "rows: no row has {key} = {value}"),
            Self::NoKey => write!(f, "rows: the table has no key"),
            Self::Dtype { column, dtype } => {
                write!(
                    f,
                    "rows: column `{column}` holds {dtype}, which is not read as a cell"
                )
            }
            Self::AtRow { position, why } => {
                let why: Vec<String> = why.iter().map(ToString::to_string).collect();
                write!(
                    f,
                    "rows: row {position} is not admitted by the Form: {}",
                    why.join("; ")
                )
            }
            Self::FormRefused { rows } => write!(
                f,
                "rows: the newer Form would refuse {} row(s), the first at position {}",
                rows.len(),
                rows.first().map_or(0, |(position, _)| *position)
            ),
            Self::Taxonomy(error) => write!(f, "rows: {error}"),
            Self::Polars(error) => write!(f, "rows: {error}"),
            Self::Frame(error) => write!(f, "rows: {error}"),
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
pub struct ModelTable {
    form: MeaningSchema,
    key: Option<String>,
    rows: Vec<Row>,
    positions: HashMap<FeatValue, usize>,
    /// How this table came to be, in the order it was said (see [`algebra`](super::algebra)).
    trail: Vec<String>,
}

impl ModelTable {
    /// The empty table a Form defines. `key`, if given, names an attribute that identifies a row.
    pub fn define(form: MeaningSchema, key: Option<&str>) -> Result<Self, RowRefusal> {
        Self::validate(&form, key)?;
        Ok(Self {
            form,
            key: key.map(str::to_string),
            rows: Vec::new(),
            positions: HashMap::new(),
            trail: Vec::new(),
        })
    }

    fn validate(form: &MeaningSchema, key: Option<&str>) -> Result<(), RowRefusal> {
        let issues = form.issues();
        if !issues.is_empty() {
            return Err(RowRefusal::InvalidForm(issues));
        }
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
        Ok(())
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

    /// Judge each observed row in order, preserving the position of a refusal.
    fn admit_rows(
        mut self,
        rows: impl IntoIterator<Item = Result<Row, RowRefusal>>,
    ) -> Result<Self, RowRefusal> {
        for (position, row) in rows.into_iter().enumerate() {
            self.insert(row?).map_err(|refusal| match refusal {
                RowRefusal::Inappropriate(why) => RowRefusal::AtRow { position, why },
                other => other,
            })?;
        }
        Ok(self)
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
            let value = row
                .get(key)
                .ok_or_else(|| RowRefusal::KeyRequired { key: key.clone() })?;
            if self.positions.contains_key(value) {
                return Err(RowRefusal::Duplicate {
                    key: key.clone(),
                    value: show(value),
                });
            }
            self.positions.insert(value.clone(), self.rows.len());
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
        self.positions.remove(key);
        let removed = self.rows.remove(at);
        // Keep observation order. Only the suffix moved.
        let name = self.key.as_ref().expect("position_of requires a key");
        for (offset, row) in self.rows[at..].iter().enumerate() {
            *self.positions.get_mut(&row[name]).expect("indexed row") = at + offset;
        }
        Ok(removed)
    }

    /// What `newer` as the Form would do to the table as it is: the Form's own change, and the
    /// rows it would refuse. Nothing is changed.
    pub fn propose(&self, newer: &MeaningSchema) -> Result<RowsProposal, RowRefusal> {
        Self::validate(newer, self.key())?;
        Ok(RowsProposal {
            diff: newer.diff(&self.form)?,
            refused: self.refused_by(newer),
        })
    }

    /// Take `newer` as the Form, if it refuses no row. Otherwise the table keeps its Form and
    /// the refusal names the rows.
    pub fn adopt(&mut self, newer: MeaningSchema) -> Result<SchemaDiff, RowRefusal> {
        let RowsProposal { diff, refused } = self.propose(&newer)?;
        if !refused.is_empty() {
            return Err(RowRefusal::FormRefused { rows: refused });
        }
        self.form = newer;
        Ok(diff)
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

    pub(super) fn position_of(&self, key: &FeatValue) -> Result<usize, RowRefusal> {
        let Some(name) = &self.key else {
            return Err(RowRefusal::NoKey);
        };
        self.positions
            .get(key)
            .copied()
            .ok_or_else(|| RowRefusal::Missing {
                key: name.clone(),
                value: show(key),
            })
    }
}

impl ModelTable {
    /// Read the Node appearance under the Form, checking every row.
    pub fn over(
        form: MeaningSchema,
        base: &BaseFrame,
        key: Option<&str>,
    ) -> Result<Self, RowRefusal> {
        let formed = Self::define(form, key)?;
        if base.row_count() == 0 {
            return Ok(formed);
        }
        let columns = base
            .column_names()
            .into_iter()
            .map(|name| {
                let column = base.node().property(&name)?;
                Ok::<_, RowRefusal>((name, column))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let rows = (0..base.row_count()).map(|position| {
            columns
                .iter()
                .map(|(name, column)| Ok((name.clone(), cell_of(name, &column.get(position)?)?)))
                .collect::<Result<Row, RowRefusal>>()
        });
        formed.admit_rows(rows)
    }

    /// Build the typed BaseFrame appearance of the admitted rows.
    pub fn appearance(&self) -> Result<BaseFrame, RowRefusal> {
        self.appearance_of(self.rows.iter())
    }

    pub(super) fn appearance_of<'a>(
        &self,
        rows: impl ExactSizeIterator<Item = &'a Row> + Clone,
    ) -> Result<BaseFrame, RowRefusal> {
        let mut table = Table::new("model").with_height(rows.len());
        for (attribute, meaning) in self.form().entries() {
            let cells = rows.clone().map(|row| row.get(attribute));
            table = match meaning {
                Meaning::Number => table.opt_i64(
                    attribute,
                    cells
                        .map(|cell| match cell {
                            Some(FeatValue::Number(value)) => Some(*value),
                            _ => None,
                        })
                        .collect(),
                ),
                Meaning::Flag => table.opt_bool(
                    attribute,
                    cells
                        .map(|cell| match cell {
                            Some(FeatValue::Bool(value)) => Some(*value),
                            _ => None,
                        })
                        .collect(),
                ),
                _ => table.opt_text(
                    attribute,
                    cells
                        .map(|cell| match cell {
                            Some(FeatValue::Text(value)) => Some(value.clone()),
                            _ => None,
                        })
                        .collect(),
                ),
            };
        }
        table.build_base().map_err(RowRefusal::Frame)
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
    form.propagate(&FeatStruct::Dict(row.clone()))
        .map(|_| ())
        .map_err(RowRefusal::Inappropriate)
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
        builder
            .license_atoms("material", ["steel", "brass", "copper"])
            .unwrap();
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

    fn table() -> ModelTable {
        ModelTable::define(parts_form(), Some("sku")).unwrap()
    }

    #[test]
    fn keys_survive_removal_reinsertion_and_failed_revisions() {
        let mut parts = table();
        for sku in [4, 8, 12] {
            parts.insert(row(sku, "bolt", "steel", 3)).unwrap();
        }
        parts.delete(&8.into()).unwrap();
        assert_eq!(
            parts.read(&12.into()).unwrap(),
            &row(12, "bolt", "steel", 3)
        );
        parts.insert(row(8, "bolt", "brass", 9)).unwrap();
        let invalid = parts.form().clone().agree("kind", "missing");
        assert!(matches!(
            parts.adopt(invalid),
            Err(RowRefusal::InvalidForm(_))
        ));
        assert_eq!(parts.read(&8.into()).unwrap(), &parts.rows()[2]);
        assert_eq!(parts.read(&4.into()).unwrap(), &parts.rows()[0]);
        let restored =
            ModelTable::over(parts_form(), &parts.appearance().unwrap(), Some("sku")).unwrap();
        assert_eq!(restored.rows(), parts.rows());
        assert_eq!(restored.read(&12.into()).unwrap(), &parts.rows()[1]);
    }

    #[test]
    fn indirect_disagreement_cannot_enter_a_table_or_its_revision() {
        let form = MeaningSchema::new().number("a").number("b").number("c");
        let stronger = form.clone().agree("a", "b").agree("b", "c");
        let row = Row::from([(s("a"), 1.into()), (s("c"), 2.into())]);
        let mut table = ModelTable::define(form, Some("a")).unwrap();
        table.insert(row.clone()).unwrap();
        assert!(matches!(
            table.adopt(stronger.clone()),
            Err(RowRefusal::FormRefused { .. })
        ));
        assert_eq!(table.read(&1.into()).unwrap(), &row);
        let mut checked = ModelTable::define(stronger, Some("a")).unwrap();
        assert!(matches!(
            checked.insert(row),
            Err(RowRefusal::Inappropriate(_))
        ));
        assert!(checked.is_empty());
    }

    #[test]
    fn the_form_defines_a_typed_empty_table() {
        let frame = table().appearance().unwrap();
        assert_eq!(frame.row_count(), 0);
        let names = frame.column_names();
        assert_eq!(names, ["kind", "material", "qty", "sku", "stocked"]);
        let dtypes: Vec<String> = frame
            .dataframe()
            .dtypes()
            .iter()
            .map(|d| d.to_string())
            .collect();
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
        assert!(matches!(
            parts.insert(keyless),
            Err(RowRefusal::KeyRequired { .. })
        ));
    }

    #[test]
    fn update_judges_the_changed_row_whole_and_delete_returns_the_row() {
        let mut parts = table();
        parts.insert(row(1, "bolt", "steel", 40)).unwrap();
        let before = parts
            .update(
                &FeatValue::Number(1),
                Row::from([(s("qty"), FeatValue::Number(35))]),
            )
            .unwrap();
        assert_eq!(before.get("qty"), Some(&FeatValue::Number(40)));
        assert_eq!(
            parts.read(&FeatValue::Number(1)).unwrap().get("qty"),
            Some(&FeatValue::Number(35))
        );

        let refused = parts
            .update(
                &FeatValue::Number(1),
                Row::from([(s("material"), FeatValue::text("wood"))]),
            )
            .unwrap_err();
        assert!(matches!(refused, RowRefusal::Inappropriate(_)));
        assert_eq!(
            parts.read(&FeatValue::Number(1)).unwrap().get("material"),
            Some(&FeatValue::text("steel")),
            "a refused update changes nothing"
        );
        assert!(matches!(
            parts.update(
                &FeatValue::Number(1),
                Row::from([(s("sku"), FeatValue::Number(2))])
            ),
            Err(RowRefusal::BadKey { .. })
        ));
        let gone = parts.delete(&FeatValue::Number(1)).unwrap();
        assert_eq!(gone.get("kind"), Some(&FeatValue::text("bolt")));
        assert!(matches!(
            parts.delete(&FeatValue::Number(1)),
            Err(RowRefusal::Missing { .. })
        ));
    }

    #[test]
    fn what_a_row_leaves_out_is_unsaid_and_appears_as_null() {
        let mut parts = table();
        parts
            .insert(Row::from([
                (s("sku"), FeatValue::Number(7)),
                (s("kind"), FeatValue::text("part")),
            ]))
            .unwrap();
        let frame = parts.appearance().unwrap();
        assert_eq!(frame.row_count(), 1);
        assert_eq!(frame.node().property("qty").unwrap().null_count(), 1);
    }

    #[test]
    fn a_dataframe_that_exists_is_taken_under_a_form_row_by_row() {
        let mut parts = table();
        parts.insert(row(1, "bolt", "steel", 40)).unwrap();
        parts.insert(row(2, "resistor", "copper", 500)).unwrap();
        let frame = parts.appearance().unwrap();

        let again = ModelTable::over(parts_form(), &frame, Some("sku")).unwrap();
        assert_eq!(again.rows(), parts.rows());

        // under a Form that has no `resistor`, the second row is refused, by position
        let mut narrower = FormBuilder::revising(parts_form());
        narrower.drop_sort("resistor").unwrap();
        let refusal = ModelTable::over(narrower.build().unwrap(), &frame, Some("sku")).unwrap_err();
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
        assert!(
            parts.form().taxonomy().unwrap().contains("resistor"),
            "the Form was not taken"
        );

        parts.adopt(revision.build().unwrap()).unwrap();
        assert!(parts.form().taxonomy().unwrap().contains("capacitor"));
    }

    #[test]
    fn a_form_with_a_node_is_not_a_table_yet() {
        let form = MeaningSchema::new().node("agr", MeaningSchema::new().number("num"));
        assert!(matches!(
            ModelTable::define(form, None),
            Err(RowRefusal::NotAColumn { .. })
        ));
        assert!(matches!(
            ModelTable::define(MeaningSchema::new().number("a"), Some("b")),
            Err(RowRefusal::BadKey { .. })
        ));
    }
}
