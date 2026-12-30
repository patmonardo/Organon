//! History connects successive appearances and retains the evidence of a Fit.
//! A Fit may use a different population from the next prediction. Only a
//! continuation over the previous output inherits its sequence of records.
//!
//! FrameFolder saves the Image separately. SeedFrames stores input evidence,
//! a carried Seed and any changed result under `history/seed`. A named Seed
//! is read directly from the Feature referenced by the Model.

use super::stage::MetaFrameMaterialization;
use crate::collections::dataframe::pl::DataType;
use crate::collections::dataset::{
    base_frame::BaseFrame,
    core::frame::{ConceptDriver, ConceptFrames, FrameError, FrameSchema},
    core::table::Table,
    feature::{FeatStruct, FeatStructFrames, FeatureFrames},
    lab::compile::OntologyDataFrameImage,
    meta_frame::{MetaFrame, MetaFrameError},
    model::{Evidence, ModelSpec, OutsideSeed, SeedCheck, SeedForce, SeedReadError, UnknownSeed},
    plan::{Admission, JudgmentInput, Plan},
};
use std::sync::Arc;

/// The checked ground of one Plan inference in a materialized stage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InferenceRecord {
    pub premise: String,
    pub output: String,
    pub attribute: String,
    pub specific_sort: String,
    pub general_sort: String,
    pub taxonomy_fingerprint: String,
}

/// The record one stage leaves behind: which Model ran, what it admitted and
/// refused, the image it realized, and the shape of the appearance it produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageRecord {
    pub model: String,
    pub plan: Option<String>,
    pub admission: Admission,
    pub image: OntologyDataFrameImage,
    pub rows: usize,
    pub columns: Vec<String>,
    /// The Beginning of the dyad: the fingerprint of the source this stage started
    /// from. It equals the previous stage's `end`, by construction in memory and by
    /// check on disk.
    pub beginning: String,
    /// The End of the dyad: the fingerprint of the appearance this stage concluded.
    pub end: String,
    /// The essence this stage's doing evidenced: the seed unified with the marks
    /// of the Features that were executed. A mark whose Feature was refused is not
    /// evidenced, so it does not persist.
    pub essence: Option<FeatStruct>,
    /// Check the Seed on the input before a filter can hide counterexamples.
    pub seed_input: Option<Result<SeedCheck, SeedReadError>>,
    /// The taxonomy grounds of Plan inferences validated for this stage.
    pub inferences: Vec<InferenceRecord>,
}

#[derive(Debug, Clone, Default)]
pub(in crate::collections::dataset) struct History {
    lineage: Vec<StageRecord>,
    last_fit: Option<Arc<StageRecord>>,
}

impl History {
    pub(in crate::collections::dataset) fn bind(&mut self, base: &BaseFrame) {
        if self
            .lineage
            .last()
            .is_some_and(|previous| previous.end != base.fingerprint())
        {
            self.lineage.clear();
        }
    }

    pub(in crate::collections::dataset) fn remember_fit(&mut self, record: StageRecord) {
        self.last_fit = Some(Arc::new(record));
    }
}

impl MetaFrame {
    /// The stages that produced this MetaFrame's source, oldest first. Empty for
    /// a MetaFrame built over a source that is not itself an expanded MetaFrame.
    pub fn lineage(&self) -> &[StageRecord] {
        &self.history.lineage
    }

    /// The most recent fit's in-memory evidence, including refused Features.
    /// This is separate from the contiguous source history in [`Self::lineage`].
    pub fn last_fit(&self) -> Option<&StageRecord> {
        self.history.last_fit.as_deref()
    }
}

impl MetaFrameMaterialization {
    /// True when every stage began from what the one before it produced: the End of
    /// each is the Beginning of the next.
    pub fn history_is_continuous(&self) -> bool {
        self.history()
            .windows(2)
            .all(|pair| pair[1].beginning == pair[0].end)
    }

    /// The closure step, `Plan(MetaFrame) -> MetaFrame'`: this appearance becomes
    /// the source of the next MetaFrame, which carries every stage so far, and the
    /// next Model begins from the essence this stage evidenced (the Return).
    ///
    /// `plan` composes the next Plan over that source. The next Model's Features
    /// may read any column this appearance kept, including columns earlier
    /// Features added, and they must be consistent with the carried essence; they
    /// cannot read what an earlier Plan dropped. Use [`Self::then_from`] to begin
    /// from a different essence.
    pub fn then(
        &self,
        spec: ModelSpec,
        marks: Vec<JudgmentInput>,
        plan: impl FnOnce(Plan) -> Plan,
    ) -> Result<MetaFrame, MetaFrameError> {
        self.then_from(spec, self.stage().essence.clone(), marks, plan)
    }

    /// Like [`Self::then`], but the next Model begins from `seed` instead of the
    /// essence this stage evidenced.
    pub fn then_from(
        &self,
        spec: ModelSpec,
        seed: Option<FeatStruct>,
        marks: Vec<JudgmentInput>,
        plan: impl FnOnce(Plan) -> Plan,
    ) -> Result<MetaFrame, MetaFrameError> {
        let source = Plan::from_dataset(self.appearance().clone());
        let mut next = MetaFrame::build(spec, seed, marks, plan(source))?
            .with_seed_force(self.meta_frame().seed_force());
        next.history.lineage = self.history().to_vec();
        Ok(match self.meta_frame().schema() {
            Some(schema) => next.with_schema(schema.clone()),
            None => next,
        })
    }

    /// Every refusal across every stage as one BaseFrame with columns `stage`
    /// (index into [`Self::history`]), `model`, `feature`, `reason`, `ground`.
    pub fn history_refusals_frame(&self) -> Result<BaseFrame, FrameError> {
        Admission::history_refusals_frame(
            self.history()
                .iter()
                .map(|stage| (stage.model.as_str(), &stage.admission)),
        )
    }
}

const FEATSTRUCT_NODES: &str = "featstruct_nodes";
const FEATSTRUCT_EDGES: &str = "featstruct_edges";

const SEED_INPUT: &str = "seed_input";
const SEED_OUTSIDE: &str = "seed_outside";
const SEED_UNKNOWN: &str = "seed_unknown";

const STATE: &str = "state";
const CARRIED: &str = "carried";
const RESULT: &str = "result";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SeedFrames {
    // A named binding supplies its own force. Otherwise preserve the Plan's
    // force for replay and continuation, including stages with no input mark.
    pub fallback_force: Option<SeedForce>,
    pub carried: Option<FeatStruct>,
    pub result: Option<FeatStruct>,
    pub seed_input: Option<Result<SeedCheck, SeedReadError>>,
}

impl SeedFrames {
    /// Resolve the declaration and stage history together, checking the source.
    pub fn resolve(
        &self,
        model: &crate::collections::dataset::model::ModelRecord,
        features: &FeatureFrames,
    ) -> Result<(Option<FeatStruct>, SeedForce), FrameError> {
        let mark = model.resolve_seed(features)?;
        match (model.seed_feature(), self.fallback_force) {
            (Some((_, force)), None) => Ok((mark.cloned(), force)),
            (None, Some(force)) => Ok((self.carried.clone(), force)),
            _ => Err(refused(
                "stage history and Model disagree on the Seed source",
            )),
        }
    }

    pub fn of(stage: &MetaFrameMaterialization) -> Self {
        let prepared = stage.meta_frame().essence();
        let record = stage.stage();
        let named = prepared.seed_feature.is_some();
        Self {
            fallback_force: (!named).then_some(prepared.seed_force),
            carried: if named { None } else { prepared.seed.clone() },
            result: if record.essence == prepared.seed {
                None
            } else {
                record.essence.clone()
            },
            seed_input: record.seed_input.clone(),
        }
    }
}

fn refused(ground: impl Into<String>) -> FrameError {
    FrameError::refused(SeedFrames::COMPONENT, ground)
}

impl ConceptDriver for SeedFrames {
    const COMPONENT: &'static str = "seed";

    fn schemas() -> Vec<FrameSchema> {
        let text = || DataType::String;
        let mut schemas = vec![
            FrameSchema::closed(STATE, [("fallback_force", text())]),
            FrameSchema::closed(
                SEED_INPUT,
                [
                    ("status", text()),
                    ("ground", text()),
                    ("preview", DataType::Boolean),
                    ("rows_checked", DataType::UInt64),
                    ("source_rows", DataType::UInt64),
                    ("fingerprint", text()),
                    ("holds", DataType::UInt64),
                    ("column_missing", text()),
                ],
            ),
            FrameSchema::closed(
                SEED_OUTSIDE,
                [
                    ("row", DataType::UInt64),
                    ("value", text()),
                    ("ground", text()),
                ],
            ),
            FrameSchema::closed(
                SEED_UNKNOWN,
                [("row", DataType::UInt64), ("ground", text())],
            ),
        ];
        schemas.extend(FeatStructFrames::schemas(
            FEATSTRUCT_NODES,
            FEATSTRUCT_EDGES,
        ));
        schemas
    }

    fn to_frames(&self) -> Result<ConceptFrames, FrameError> {
        let c = Self::COMPONENT;
        let structures = [(CARRIED, &self.carried), (RESULT, &self.result)]
            .into_iter()
            .filter_map(|(id, mark)| mark.as_ref().map(|m| (id, m)));
        let (nodes, edges) = FeatStructFrames::from_structs(structures).to_bases()?;
        let (input, outside, unknown) = seed_input_frames(c, &self.seed_input)?;
        let state = Table::new(c)
            .opt_text(
                "fallback_force",
                vec![self.fallback_force.map(|f| f.as_str().to_owned())],
            )
            .build_base()?;
        Ok(ConceptFrames::new()
            .with_base(STATE, state)
            .with_base(SEED_INPUT, input)
            .with_base(SEED_OUTSIDE, outside)
            .with_base(SEED_UNKNOWN, unknown)
            .with_base(FEATSTRUCT_NODES, nodes)
            .with_base(FEATSTRUCT_EDGES, edges))
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        let c = Self::COMPONENT;
        let state = frames.rows(c, STATE)?;
        state.one()?;
        let fallback_force = state
            .opt_text("fallback_force")?
            .remove(0)
            .map(|v| SeedForce::parse(&v).ok_or_else(|| refused("unknown fallback force")))
            .transpose()?;
        let structures =
            FeatStructFrames::read_named(frames, c, FEATSTRUCT_NODES, FEATSTRUCT_EDGES)?;
        if structures
            .featstruct_ids()
            .iter()
            .any(|s| s != CARRIED && s != RESULT)
        {
            return Err(refused("unexpected FeatStruct in Seed history"));
        }
        let carried = structures.get(CARRIED).map_err(refused)?;
        if fallback_force.is_none() && carried.is_some() {
            return Err(refused(
                "a named Seed cannot also carry an input FeatStruct",
            ));
        }
        Ok(Self {
            seed_input: read_seed_input(frames, carried.is_some() || fallback_force.is_none())?,
            fallback_force,
            carried,
            result: structures.get(RESULT).map_err(refused)?,
        })
    }
}

// ---- the standing of the seed against the Model's input -----------------------------------------------------------------

const CHECKED: &str = "checked";
const UNREADABLE: &str = "unreadable";

/// The standing as three frames: one summary row (none when no standing was recorded), the counterexamples, and the rows unknown.
fn seed_input_frames(
    concept: &str,
    standing: &Option<Result<SeedCheck, SeedReadError>>,
) -> Result<(BaseFrame, BaseFrame, BaseFrame), FrameError> {
    let mut outside = (
        Vec::<u64>::new(),
        Vec::<String>::new(),
        Vec::<String>::new(),
    );
    let mut unknown = (Vec::<u64>::new(), Vec::<String>::new());
    let summary = match standing {
        None => Table::new(concept)
            .text("status", Vec::<String>::new())
            .opt_text("ground", vec![])
            .opt_bool("preview", vec![])
            .opt_u64("rows_checked", vec![])
            .opt_u64("source_rows", vec![])
            .opt_text("fingerprint", vec![])
            .opt_u64("holds", vec![])
            .opt_text("column_missing", vec![]),
        Some(Err(error)) => Table::new(concept)
            .text("status", [UNREADABLE.to_string()])
            .opt_text("ground", vec![Some(error.ground.clone())])
            .opt_bool("preview", vec![Some(error.evidence.preview)])
            .opt_u64(
                "rows_checked",
                vec![Some(error.evidence.rows_checked as u64)],
            )
            .opt_u64("source_rows", vec![Some(error.evidence.source_rows as u64)])
            .opt_text(
                "fingerprint",
                vec![Some(error.evidence.fingerprint.clone())],
            )
            .opt_u64("holds", vec![None])
            .opt_text("column_missing", vec![None]),
        Some(Ok(check)) => {
            let evidence = check.evidence.as_ref().ok_or_else(|| {
                refused("a stored standing of the seed must record the evidence it was made over (full or preview, and the fingerprint)")
            })?;
            for row in &check.outside {
                outside.0.push(row.row as u64);
                outside.1.push(row.value.clone());
                outside.2.push(row.ground.clone());
            }
            for row in &check.unknown {
                unknown.0.push(row.row as u64);
                unknown.1.push(row.ground.clone());
            }
            Table::new(concept)
                .text("status", [CHECKED.to_string()])
                .opt_text("ground", vec![None])
                .opt_bool("preview", vec![Some(evidence.preview)])
                .opt_u64("rows_checked", vec![Some(check.rows as u64)])
                .opt_u64("source_rows", vec![Some(evidence.source_rows as u64)])
                .opt_text("fingerprint", vec![Some(evidence.fingerprint.clone())])
                .opt_u64("holds", vec![Some(check.holds as u64)])
                .opt_text("column_missing", vec![check.column_missing.clone()])
        }
    };
    Ok((
        summary.build_base()?,
        Table::new(concept)
            .u64("row", outside.0)
            .text("value", outside.1)
            .text("ground", outside.2)
            .build_base()?,
        Table::new(concept)
            .u64("row", unknown.0)
            .text("ground", unknown.1)
            .build_base()?,
    ))
}

/// Read the standing back, checking it as it is read: the evidence must be coherent (a full check saw the whole source; no more rows
/// seen than the source has), every row listed must be a row that was seen, none twice or in both lists, and the counts must add up.
fn read_seed_input(
    frames: &ConceptFrames,
    has_seed: bool,
) -> Result<Option<Result<SeedCheck, SeedReadError>>, FrameError> {
    let c = SeedFrames::COMPONENT;
    let summary = frames.rows(c, SEED_INPUT)?;
    let (outside, unknown) = (frames.rows(c, SEED_OUTSIDE)?, frames.rows(c, SEED_UNKNOWN)?);
    if summary.is_empty() {
        if !outside.is_empty() || !unknown.is_empty() {
            return Err(refused("the standing of the seed has rows, but no summary"));
        }
        return Ok(None);
    }
    summary.one()?;
    if !has_seed {
        return Err(refused(
            "a standing of the seed is stored, but the Model has no seed",
        ));
    }
    let status = summary.text("status")?.remove(0);
    let ground = summary.opt_text("ground")?.remove(0);
    if status == UNREADABLE {
        let ground =
            ground.ok_or_else(|| refused("an unreadable seed is stored without its ground"))?;
        if !outside.is_empty() || !unknown.is_empty() {
            return Err(refused(
                "a seed that could not be read has counterexamples or unknown rows",
            ));
        }
        if summary.opt_u64("holds")?.remove(0).is_some()
            || summary.opt_text("column_missing")?.remove(0).is_some()
        {
            return Err(refused("an unreadable seed has checked-row results"));
        }
        let preview = summary.opt_bool("preview")?.remove(0).ok_or_else(|| {
            refused("an unreadable standing does not say whether it was a preview")
        })?;
        let rows_checked = summary
            .opt_u64("rows_checked")?
            .remove(0)
            .ok_or_else(|| refused("an unreadable standing has no rows checked"))?;
        let source_rows = summary
            .opt_u64("source_rows")?
            .remove(0)
            .ok_or_else(|| refused("an unreadable standing has no source row count"))?;
        let fingerprint = summary
            .opt_text("fingerprint")?
            .remove(0)
            .filter(|print| !print.is_empty())
            .ok_or_else(|| refused("an unreadable standing has no input fingerprint"))?;
        if rows_checked > source_rows || (!preview && rows_checked != source_rows) {
            return Err(refused(
                "an unreadable standing has incoherent input row counts",
            ));
        }
        return Ok(Some(Err(SeedReadError {
            ground,
            evidence: Evidence {
                preview,
                rows_checked: rows_checked as usize,
                source_rows: source_rows as usize,
                fingerprint,
            },
        })));
    }
    if status != CHECKED {
        return Err(refused(format!(
            "`{status}` is not the status of a standing (`{CHECKED}` or `{UNREADABLE}`)"
        )));
    }
    if ground.is_some() {
        return Err(refused("a checked standing carries a ground"));
    }
    let need = |what: &str, value: Option<u64>| {
        value.ok_or_else(|| refused(format!("a checked standing has no `{what}`")))
    };
    let rows_checked = need("rows_checked", summary.opt_u64("rows_checked")?.remove(0))?;
    let source_rows = need("source_rows", summary.opt_u64("source_rows")?.remove(0))?;
    let holds = need("holds", summary.opt_u64("holds")?.remove(0))?;
    let preview = summary
        .opt_bool("preview")?
        .remove(0)
        .ok_or_else(|| refused("a checked standing does not say whether it was a preview"))?;
    let fingerprint = summary
        .opt_text("fingerprint")?
        .remove(0)
        .filter(|print| !print.is_empty())
        .ok_or_else(|| refused("a checked standing has no fingerprint of the rows it saw"))?;
    let column_missing = summary.opt_text("column_missing")?.remove(0);

    if rows_checked > source_rows {
        return Err(refused(format!(
            "the check saw {rows_checked} rows of a source of {source_rows}"
        )));
    }
    if !preview && rows_checked != source_rows {
        return Err(refused(format!("a full check saw {rows_checked} of {source_rows} rows: only a preview sees part of the source")));
    }

    let (outside_rows, outside_values, outside_grounds) = (
        outside.u64("row")?,
        outside.text("value")?,
        outside.text("ground")?,
    );
    let (unknown_rows, unknown_grounds) = (unknown.u64("row")?, unknown.text("ground")?);
    let strictly_within = |rows: &[u64], what: &str| -> Result<(), FrameError> {
        for pair in rows.windows(2) {
            if pair[0] >= pair[1] {
                return Err(refused(format!(
                    "the {what} rows are not strictly increasing ({} then {})",
                    pair[0], pair[1]
                )));
            }
        }
        match rows.last() {
            Some(last) if *last >= rows_checked => Err(refused(format!(
                "a {what} row {last} is not among the {rows_checked} rows the check saw"
            ))),
            _ => Ok(()),
        }
    };
    strictly_within(&outside_rows, "counterexample")?;
    strictly_within(&unknown_rows, "unknown")?;
    if let Some(both) = outside_rows.iter().find(|row| unknown_rows.contains(row)) {
        return Err(refused(format!(
            "row {both} is both a counterexample and unknown"
        )));
    }
    if column_missing.is_some() {
        if holds != 0 || !outside_rows.is_empty() || !unknown_rows.is_empty() {
            return Err(refused("a standing whose column is missing has rows that hold, are outside, or are listed unknown"));
        }
    } else if holds + outside_rows.len() as u64 + unknown_rows.len() as u64 != rows_checked {
        return Err(refused(format!(
            "the counts do not add up: {holds} hold, {} are outside, {} are unknown, but {rows_checked} rows were seen",
            outside_rows.len(),
            unknown_rows.len()
        )));
    }

    Ok(Some(Ok(SeedCheck {
        rows: rows_checked as usize,
        holds: holds as usize,
        outside: outside_rows
            .into_iter()
            .zip(outside_values)
            .zip(outside_grounds)
            .map(|((row, value), ground)| OutsideSeed {
                row: row as usize,
                value,
                ground,
            })
            .collect(),
        unknown: unknown_rows
            .into_iter()
            .zip(unknown_grounds)
            .map(|(row, ground)| UnknownSeed {
                row: row as usize,
                ground,
            })
            .collect(),
        column_missing,
        evidence: Some(Evidence {
            preview,
            rows_checked: rows_checked as usize,
            source_rows: source_rows as usize,
            fingerprint,
        }),
    })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataset::core::frame::testing::round_trip;

    fn s(text: &str) -> String {
        text.into()
    }

    fn named() -> SeedFrames {
        SeedFrames {
            fallback_force: None,
            carried: None,
            result: None,
            seed_input: None,
        }
    }

    /// Four rows seen of ten (a preview): 0 and 2 hold, 1 is unknown (null), 3 is a counterexample.
    fn standing() -> SeedCheck {
        SeedCheck {
            rows: 4,
            holds: 2,
            outside: vec![OutsideSeed { row: 3, value: s("tree"), ground: s("row 3: `kind` = `tree` is not at or below `animal`") }],
            unknown: vec![UnknownSeed { row: 1, ground: s("row 1: `kind` is null in the input, so whether the seed holds of it is unknown") }],
            column_missing: None,
            evidence: Some(Evidence { preview: true, rows_checked: 4, source_rows: 10, fingerprint: s("abc123") }),
        }
    }

    fn with_standing(check: SeedCheck) -> SeedFrames {
        SeedFrames {
            seed_input: Some(Ok(check)),
            ..named()
        }
    }

    #[test]
    fn the_standing_of_the_seed_with_its_evidence_round_trips_and_is_part_of_the_fingerprint() {
        let stored = with_standing(standing());
        let back = round_trip(&stored);
        assert_eq!(back, stored);
        let check = back.seed_input.clone().unwrap().unwrap();
        assert_eq!(check.evidence.unwrap().fingerprint, "abc123");
        assert_ne!(
            stored.fingerprint().unwrap(),
            named().fingerprint().unwrap()
        );

        // a seed that could not be read is stored with its ground
        let unreadable = SeedFrames {
            seed_input: Some(Err(SeedReadError {
                ground: s("the Model's Form has no hierarchy to read the seed under"),
                evidence: Evidence {
                    preview: true,
                    rows_checked: 4,
                    source_rows: 10,
                    fingerprint: s("abc123"),
                },
            })),
            ..named()
        };
        assert_eq!(round_trip(&unreadable), unreadable);

        // a column that was missing: every row unknown, none listed
        let mut missing = standing();
        missing.holds = 0;
        missing.outside.clear();
        missing.unknown.clear();
        missing.column_missing = Some(s("the input has no column `kind`"));
        assert_eq!(
            round_trip(&with_standing(missing.clone())),
            with_standing(missing)
        );
    }

    #[test]
    fn a_standing_the_evidence_does_not_support_is_refused_as_it_is_written_with_its_ground() {
        let refused = |edit: &dyn Fn(&mut SeedCheck)| {
            let mut check = standing();
            edit(&mut check);
            with_standing(check)
                .frames()
                .unwrap_err()
                .ground()
                .to_string()
        };
        assert!(refused(&|c| c.holds = 5).contains("the counts do not add up"));
        assert!(
            refused(&|c| c.outside[0].row = 9).contains("is not among the 4 rows the check saw")
        );
        assert!(refused(&|c| c.unknown[0].row = 3).contains("both a counterexample and unknown"));
        assert!(refused(&|c| {
            c.outside.push(OutsideSeed {
                row: 2,
                value: s("x"),
                ground: s("g"),
            });
            c.holds = 1;
        })
        .contains("not strictly increasing"));
        assert!(refused(&|c| c.evidence.as_mut().unwrap().source_rows = 3)
            .contains("saw 4 rows of a source of 3"));
        assert!(refused(&|c| c.evidence.as_mut().unwrap().preview = false)
            .contains("only a preview sees part of the source"));
        assert!(
            refused(&|c| c.evidence.as_mut().unwrap().fingerprint = String::new())
                .contains("no fingerprint")
        );
        assert!(refused(&|c| c.evidence = None).contains("must record the evidence"));
        assert!(refused(&|c| {
            c.column_missing = Some(s("no such column"));
        })
        .contains("column is missing"));

        // a standing of a seed the Model does not have
        let seedless = SeedFrames {
            fallback_force: Some(SeedForce::Focus),
            seed_input: Some(Ok(standing())),
            ..named()
        };
        assert!(seedless
            .frames()
            .unwrap_err()
            .ground()
            .contains("the Model has no seed"));
    }
}
