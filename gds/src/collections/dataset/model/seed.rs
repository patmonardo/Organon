//! The Model's Seed is checked against rows according to its force ([`SeedForce`]).
//! Named Seeds reference a Feature. The Plan judges the input and the
//! Feature history driver persists the evidence in `history/seed`.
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

/// What a check saw of the source it was given. In `Preview` mode the Model is given only the first preview rows of the
/// source, so a standing over that input is **not** standing over the full source; and the fingerprint is of exactly the
/// rows the check saw, so the standing can be verified against them later.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evidence {
    /// The stage ran in `Preview` mode.
    pub preview: bool,
    /// The rows the check saw.
    pub rows_checked: usize,
    /// The rows the whole source has (equal to `rows_checked` unless the preview truncated it).
    pub source_rows: usize,
    /// The fingerprint of the frame the check saw: the stage's Beginning.
    pub fingerprint: String,
}

/// Why a seed could not be read, together with the input against which that was discovered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedReadError {
    pub ground: String,
    pub evidence: Evidence,
}

impl Evidence {
    /// The check saw only part of the source.
    pub fn is_partial(&self) -> bool {
        self.rows_checked < self.source_rows
    }

    /// How the input is named in a verdict: `input`, or `preview input (3 of 10 source rows)` when it is partial.
    pub fn named(&self) -> String {
        if self.is_partial() {
            format!("preview input ({} of {} source rows)", self.rows_checked, self.source_rows)
        } else {
            "input".to_string()
        }
    }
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
    /// What the check saw of the source (set on the Model's input check; `None` on the appearance's).
    pub evidence: Option<Evidence>,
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
pub(crate) fn one_test(mark: &FeatStruct) -> Option<(String, String)> {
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
    evidence: Option<Evidence>,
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
            evidence,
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
        evidence,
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

/// What the check means for the Model, stated. Nothing is changed by it: neither the rows nor the seed. `source` is the
/// evidence of the Model's input: when that was only a preview of the source, the verdict says so, for the input and for the
/// appearance made from it.
pub fn verdict(
    force: SeedForce,
    sentence: &str,
    scope: &str,
    check: &Result<SeedCheck, String>,
    source: Option<&Evidence>,
) -> String {
    let check = match check {
        Err(ground) => {
            let scope = source.map_or_else(|| scope.to_string(), Evidence::named);
            let partial = source.filter(|evidence| evidence.is_partial()).map(|evidence| {
                format!(" This is standing over the preview of the source ({} of {} rows), not over the full source.",
                    evidence.rows_checked, evidence.source_rows)
            }).unwrap_or_default();
            return format!("the seed cannot be read against the {scope}: {ground}.{partial}");
        }
        Ok(check) => check,
    };
    // the input names itself (`preview input (3 of 10 source rows)`); the appearance keeps its name
    let scope = check.evidence.as_ref().map_or_else(|| scope.to_string(), Evidence::named);
    let (outside, unknown) = (check.outside.len(), check.unknown_rows());
    let partial = source
        .filter(|evidence| evidence.is_partial())
        .map(|evidence| {
            format!(
                " This is standing over the preview of the source ({} of {} rows), not over the full source.",
                evidence.rows_checked, evidence.source_rows
            )
        })
        .unwrap_or_default();
    let text = if let Some(ground) = &check.column_missing {
        match force {
            SeedForce::Axiom => format!(
                "the axiom {sentence} is neither confirmed nor falsified on the {scope}: {ground}, so all {} row(s) are unknown",
                check.rows
            ),
            SeedForce::Focus => format!("whether the {scope}'s rows are within the Model's focus {sentence} is unknown: {ground}"),
        }
    } else {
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
    };
    if partial.is_empty() || text.ends_with('.') {
        format!("{text}{partial}")
    } else {
        format!("{text}.{partial}")
    }
}

/// What the Plan hid: counterexamples the **input** has that the **appearance** does not show, by dropping the tested
/// column or filtering rows. This is a **count comparison** and nothing more: rows are positions, not identities, so it
/// cannot say *which* rows disappeared. `None` when the appearance shows at least as many counterexamples as the input
/// (or the input has none).
pub fn hidden_by_plan(input: &Result<SeedCheck, String>, appearance: &Result<SeedCheck, String>) -> Option<String> {
    let seen_in_input = input.as_ref().ok()?.outside.len();
    if seen_in_input == 0 {
        return None;
    }
    let appearance = appearance.as_ref().ok()?;
    if let Some(ground) = &appearance.column_missing {
        return Some(format!(
            "by count: the Plan dropped the tested column ({ground}), so the {seen_in_input} counterexample(s) in the input are not visible in the \
             appearance. This cannot say which rows. The input standing stands."
        ));
    }
    let shown = appearance.outside.len();
    (shown < seen_in_input).then(|| {
        format!(
            "by count: the input has {seen_in_input} counterexample(s) and the appearance shows {shown}, so the Plan removed {}. \
             This cannot say which rows. The input standing stands.",
            seen_in_input - shown
        )
    })
}

/// What the Model's seed *asserts* of the rows the Model is applied to.
///
/// The seed (`[kind='animal']`) was always unified with the marks of Features, but nothing said what it claims of
/// the data. A Model that accounts for its own application to the many must say, and this names the two readings.
/// Provisional (`doc/JUDGMENT-SUBJECT-AND-SCOPE.md`); the default is the reading the code already applied to
/// questions, and can be revisited.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SeedForce {
    /// The seed holds of **every** row. A row judgment that contradicts it can never be true of any row, so the
    /// Model cannot be asked it ([`crate::collections::dataset::plan::prep::Modality::Impossible`]); and a row of the data that does not satisfy the seed
    /// *challenges the Model*: it is reported as a counterexample (`MetaFrameMaterialization::judgments`), and
    /// neither the row nor the seed is changed.
    #[default]
    Axiom,
    /// The seed names what the Model is **about**. A row outside it is outside the Model's domain, not a
    /// counterexample; a question that contradicts it is still meaningful, so it is not refused on that ground.
    Focus,
}

impl SeedForce {
    pub fn as_str(self) -> &'static str {
        match self {
            SeedForce::Axiom => "axiom",
            SeedForce::Focus => "focus",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "axiom" => Some(SeedForce::Axiom),
            "focus" => Some(SeedForce::Focus),
            _ => None,
        }
    }
}
