//! The Model's seed checked against rows, by its force ([`SeedForce`]).
//!
//! The seed is checked against the Model's **input** (the source, before any Feature or Plan runs) and recorded
//! on the stage, so a Plan cannot make a counterexample disappear from the Model's record by filtering its row or
//! dropping its column. The resulting **appearance** is checked separately, and the report says when the Plan hid
//! a counterexample the input has.
//!
//! A row whose tested value is null, or a source with no such column, is **unknown**, with a ground: it is not
//! counted as satisfying the axiom. Rows are positions in the frame checked, not stable identities.
//!
//! Provisional (see `doc/JUDGMENT-SUBJECT-AND-SCOPE.md`). `Axiom` is the provisional default force.

use crate::collections::dataframe::pl::DataFrame;
use crate::collections::dataset::feature::featstruct::{FeatStruct, FeatValue};
use crate::collections::dataset::model::appropriateness::MeaningSchema;
use crate::collections::dataset::model::prep::SeedForce;

/// A row whose tested value is known and is not at or below the seed's sort.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutsideSeed {
    /// The position in the frame checked.
    pub row: usize,
    /// The value the seed tests, on that row.
    pub value: String,
    pub ground: String,
}

/// A row whose tested value is null: whether the seed holds of it is not known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownSeed {
    pub row: usize,
    pub ground: String,
}

/// The seed against the rows of one frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedCheck {
    pub rows: usize,
    /// Rows whose tested value is known and satisfies the seed.
    pub holds: usize,
    /// Rows whose tested value is known and does not: counterexamples under an axiom, out of domain under a focus.
    pub outside: Vec<OutsideSeed>,
    /// Rows whose tested value is null. Empty when the column is missing (then every row is unknown).
    pub unknown: Vec<UnknownSeed>,
    /// The ground, when the tested attribute is not a column of the frame: every row is then unknown.
    pub column_missing: Option<String>,
}

impl SeedCheck {
    /// How many rows are unknown: those with a null tested value, or all of them if the column is missing.
    pub fn unknown_rows(&self) -> usize {
        if self.column_missing.is_some() {
            self.rows
        } else {
            self.unknown.len()
        }
    }
}

/// The attribute and sort of a mark that is one attribute test, `[attribute='sort']`.
pub(super) fn one_test(mark: &FeatStruct) -> Option<(String, String)> {
    let FeatStruct::Dict(dict) = mark else {
        return None;
    };
    let mut entries = dict.iter();
    match (entries.next(), entries.next()) {
        (Some((attribute, FeatValue::Text(sort))), None) => Some((attribute.clone(), sort.clone())),
        _ => None,
    }
}

/// The seed against the rows of `df` (`scope` names the frame in grounds: `input` or `appearance`). `Err` when the
/// seed cannot be read at all: not one attribute test, no hierarchy in the Form, or a sort the hierarchy lacks.
pub fn check_seed(
    seed: &FeatStruct,
    schema: Option<&MeaningSchema>,
    df: &DataFrame,
    scope: &str,
) -> Result<SeedCheck, String> {
    let (attribute, sort) =
        one_test(seed).ok_or_else(|| "the seed is not one attribute test, `[attribute='sort']`".to_string())?;
    let taxonomy = schema
        .and_then(|schema| schema.taxonomy())
        .ok_or_else(|| "the Model's Form has no hierarchy to read the seed under".to_string())?;
    if !taxonomy.contains(&sort) {
        return Err(format!("the Form's hierarchy has no sort `{sort}`"));
    }
    let rows = df.height();
    let Ok(column) = df.column(&attribute) else {
        return Ok(SeedCheck {
            rows,
            holds: 0,
            outside: Vec::new(),
            unknown: Vec::new(),
            column_missing: Some(format!("the {scope} has no column `{attribute}`")),
        });
    };
    let tested = column
        .str()
        .map_err(|_| format!("the {scope}'s column `{attribute}` is not a string column"))?;

    let cases = taxonomy.cases(&sort);
    let mut check = SeedCheck {
        rows,
        holds: 0,
        outside: Vec::new(),
        unknown: Vec::new(),
        column_missing: None,
    };
    for row in 0..rows {
        match tested.get(row) {
            None => check.unknown.push(UnknownSeed {
                row,
                ground: format!("row {row}: `{attribute}` is null in the {scope}, so whether the seed holds of it is unknown"),
            }),
            Some(value) if cases.contains(value) => check.holds += 1,
            Some(value) => check.outside.push(OutsideSeed {
                row,
                value: value.to_string(),
                ground: format!("row {row}: `{attribute}` = `{value}` is not at or below `{sort}`"),
            }),
        }
    }
    Ok(check)
}

/// What the check means for the Model, stated. Nothing is changed by it: neither the rows nor the seed.
pub fn verdict(force: SeedForce, sentence: &str, scope: &str, check: &Result<SeedCheck, String>) -> String {
    let check = match check {
        Err(ground) => return format!("the seed cannot be read against the {scope}: {ground}"),
        Ok(check) => check,
    };
    let (outside, unknown) = (check.outside.len(), check.unknown_rows());
    if let Some(ground) = &check.column_missing {
        return match force {
            SeedForce::Axiom => format!(
                "the axiom {sentence} is neither confirmed nor falsified on the {scope}: {ground}, so all {} row(s) are unknown",
                check.rows
            ),
            SeedForce::Focus => format!(
                "whether the {scope}'s rows are within the Model's focus {sentence} is unknown: {ground}"
            ),
        };
    }
    let unknown_note = if unknown > 0 {
        format!(" {unknown} further row(s) are unknown: the tested value is null.")
    } else {
        String::new()
    };
    match force {
        SeedForce::Axiom if outside > 0 => format!(
            "the axiom {sentence} is falsified by {outside} row(s) of the {scope}: the Model is challenged.{unknown_note} \
             Neither the rows nor the seed was changed; revise the seed, or exclude those rows from the Model's domain."
        ),
        SeedForce::Axiom if unknown > 0 => format!(
            "the axiom {sentence} holds of every row of the {scope} whose tested value is known; {unknown} row(s) are unknown (null), so it is not confirmed of them"
        ),
        SeedForce::Axiom => format!("the axiom {sentence} holds of every row of the {scope}"),
        SeedForce::Focus if outside > 0 => format!(
            "{outside} row(s) of the {scope} are outside the Model's focus {sentence}: they are not counterexamples, \
             and questions about them are not refused on that ground.{unknown_note}"
        ),
        SeedForce::Focus if unknown > 0 => format!(
            "every row of the {scope} whose tested value is known is within the Model's focus {sentence}; {unknown} row(s) are unknown (null)"
        ),
        SeedForce::Focus => format!("every row of the {scope} is within the Model's focus {sentence}"),
    }
}

/// What the Plan hid: counterexamples the **input** has that the **appearance** does not show, by dropping the
/// tested column or filtering rows. Counted, not matched by row: rows are positions, not identities. `None` when
/// the appearance shows every counterexample the input has (or the input has none).
pub fn hidden_by_plan(input: &Result<SeedCheck, String>, appearance: &Result<SeedCheck, String>) -> Option<String> {
    let seen_in_input = input.as_ref().ok()?.outside.len();
    if seen_in_input == 0 {
        return None;
    }
    let appearance = appearance.as_ref().ok()?;
    if let Some(ground) = &appearance.column_missing {
        return Some(format!(
            "the Plan dropped the tested column ({ground}): the {seen_in_input} counterexample(s) in the input are not visible in the appearance. \
             The input standing stands."
        ));
    }
    let shown = appearance.outside.len();
    (shown < seen_in_input).then(|| {
        format!(
            "the Plan removed {} counterexample(s) from the appearance: the input has {seen_in_input}, the appearance shows {shown}. \
             The input standing stands.",
            seen_in_input - shown
        )
    })
}
