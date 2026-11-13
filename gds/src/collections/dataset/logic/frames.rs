//! The Logic as frames: its Concept driver for the `lf` Frame.
//!
//! What the Logic keeps at a stage (the outcome of admitting the Language modules, the formulas, and the proofs of them) is written as DataFrames and
//! rebuilt from them, with no other format:
//!
//! | frame | what it is |
//! |---|---|
//! | `logic` | one row: `beginning` and `end` (the `lf` fingerprints of the stage), `fingerprint` (the Logic's own) |
//! | `logic_admitted` | the modules admitted, in dependency order: `position`, `module` |
//! | `logic_edges` | the typed edges among them: `module`, `needs` |
//! | `logic_refused` | the modules refused: `module`, `reason`, `ground` |
//! | `logic_formulas` | the formulas: `position`, `kind`, `text`, `source` |
//! | `logic_proofs` | the attempts to prove a formula from a layer: `position`, `layer`, `guideline`, `goal`, `calculus`, `disjoint`, `proved`, `premises`, `premise_count`, `trace` |
//! | `logic_assumptions` | the extra assumptions of a proof: `proof`, `position`, `text` |
//!
//! **Transitional:** `beginning` and `end` are the stage's `lf` instance record, not the Logic's; they sit here until the root Frame holds
//! its instances (`core/frame.rs`).
//!
//! The admission outcome (admitted, edges, refused, fingerprint) is *derived* from the Language modules by admitting them again; it is stored so that
//! reading back can compare the two, and a stored outcome that the modules do not give is refused by the caller. Here, reading back checks the
//! frames: positions in order, kinds and calculi that are kinds and calculi, assumptions of a proof that is there.

use std::collections::BTreeMap;

use crate::collections::dataframe::pl::{Column, DataFrame, DataType, NamedFrom, Series};
use crate::collections::dataframe::GDSDataFrame;
use crate::collections::dataset::core::frame::{
    bools, strings, u64s, ConceptDriver, ConceptFrames, FrameError, FrameSchema,
};
use crate::collections::dataset::logic::{Calculus, Formula, ProofTrace};
use crate::form::program::ProgramFeatureKind;

/// What the `lf` Frame's Logic Concept holds at a stage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogicFrames {
    /// The `lf` Beginning of the stage (transitional: see the module docs).
    pub beginning: String,
    /// The `lf` End of the stage (transitional).
    pub end: String,
    /// The Logic's fingerprint: its modules in order, and their edges.
    pub logic: String,
    /// The modules admitted, in dependency order.
    pub admitted: Vec<String>,
    /// The edges among them: `(module, the module it needs)`.
    pub edges: Vec<(String, String)>,
    /// The modules refused: `(module, reason, ground)`.
    pub refused: Vec<(String, String, String)>,
    pub formulas: Vec<Formula>,
    pub proofs: Vec<ProofTrace>,
}

const LOGIC: &str = "logic";
const ADMITTED: &str = "logic_admitted";
const EDGES: &str = "logic_edges";
const REFUSED: &str = "logic_refused";
const FORMULAS: &str = "logic_formulas";
const PROOFS: &str = "logic_proofs";
const ASSUMPTIONS: &str = "logic_assumptions";

fn refused(ground: impl Into<String>) -> FrameError {
    FrameError::Refused {
        concept: LogicFrames::CONCEPT.to_string(),
        ground: ground.into(),
    }
}

fn text_col(name: &str, values: Vec<Option<String>>) -> Column {
    Series::new(name.into(), values).into()
}

fn some(values: impl IntoIterator<Item = String>) -> Vec<Option<String>> {
    values.into_iter().map(Some).collect()
}

impl ConceptDriver for LogicFrames {
    const CONCEPT: &'static str = "logic";

    fn schemas() -> Vec<FrameSchema> {
        let text = || DataType::String;
        vec![
            FrameSchema::closed(
                LOGIC,
                [("beginning", text()), ("end", text()), ("fingerprint", text())],
            ),
            FrameSchema::closed(ADMITTED, [("position", DataType::UInt64), ("module", text())]),
            FrameSchema::closed(EDGES, [("module", text()), ("needs", text())]),
            FrameSchema::closed(
                REFUSED,
                [("module", text()), ("reason", text()), ("ground", text())],
            ),
            FrameSchema::closed(
                FORMULAS,
                [
                    ("position", DataType::UInt64),
                    ("kind", text()),
                    ("text", text()),
                    ("source", text()),
                ],
            ),
            FrameSchema::closed(
                PROOFS,
                [
                    ("position", DataType::UInt64),
                    ("layer", text()),
                    ("guideline", text()),
                    ("goal", text()),
                    ("calculus", text()),
                    ("disjoint", DataType::Boolean),
                    ("proved", DataType::Boolean),
                    ("premises", text()),
                    ("premise_count", DataType::UInt64),
                    ("trace", text()),
                ],
            ),
            FrameSchema::closed(
                ASSUMPTIONS,
                [("proof", DataType::UInt64), ("position", DataType::UInt64), ("text", text())],
            ),
        ]
    }

    fn to_frames(&self) -> Result<ConceptFrames, FrameError> {
        let one = DataFrame::new(
            1,
            vec![
                text_col("beginning", vec![Some(self.beginning.clone())]),
                text_col("end", vec![Some(self.end.clone())]),
                text_col("fingerprint", vec![Some(self.logic.clone())]),
            ],
        )?;
        let admitted = DataFrame::new(
            self.admitted.len(),
            vec![
                Series::new("position".into(), (0..self.admitted.len() as u64).collect::<Vec<_>>()).into(),
                text_col("module", some(self.admitted.iter().cloned())),
            ],
        )?;
        let edges = DataFrame::new(
            self.edges.len(),
            vec![
                text_col("module", some(self.edges.iter().map(|e| e.0.clone()))),
                text_col("needs", some(self.edges.iter().map(|e| e.1.clone()))),
            ],
        )?;
        let refusals = DataFrame::new(
            self.refused.len(),
            vec![
                text_col("module", some(self.refused.iter().map(|r| r.0.clone()))),
                text_col("reason", some(self.refused.iter().map(|r| r.1.clone()))),
                text_col("ground", some(self.refused.iter().map(|r| r.2.clone()))),
            ],
        )?;
        let formulas = DataFrame::new(
            self.formulas.len(),
            vec![
                Series::new("position".into(), (0..self.formulas.len() as u64).collect::<Vec<_>>()).into(),
                text_col("kind", some(self.formulas.iter().map(|f| f.kind.as_str().to_string()))),
                text_col("text", some(self.formulas.iter().map(|f| f.text.clone()))),
                text_col("source", some(self.formulas.iter().map(|f| f.source.clone()))),
            ],
        )?;
        let proofs = &self.proofs;
        let proof_frame = DataFrame::new(
            proofs.len(),
            vec![
                Series::new("position".into(), (0..proofs.len() as u64).collect::<Vec<_>>()).into(),
                text_col("layer", some(proofs.iter().map(|p| p.layer.clone()))),
                text_col("guideline", some(proofs.iter().map(|p| p.guideline.clone()))),
                text_col("goal", some(proofs.iter().map(|p| p.goal.clone()))),
                text_col("calculus", some(proofs.iter().map(|p| p.calculus.as_str().to_string()))),
                Series::new("disjoint".into(), proofs.iter().map(|p| p.disjoint).collect::<Vec<_>>()).into(),
                Series::new("proved".into(), proofs.iter().map(|p| p.proved).collect::<Vec<_>>()).into(),
                text_col("premises", some(proofs.iter().map(|p| p.premises.clone()))),
                Series::new("premise_count".into(), proofs.iter().map(|p| p.premise_count as u64).collect::<Vec<_>>()).into(),
                text_col("trace", some(proofs.iter().map(|p| p.trace.clone()))),
            ],
        )?;
        let (mut proof, mut position, mut assumption) = (vec![], vec![], vec![]);
        for (at, p) in proofs.iter().enumerate() {
            for (i, text) in p.assumptions.iter().enumerate() {
                proof.push(at as u64);
                position.push(i as u64);
                assumption.push(Some(text.clone()));
            }
        }
        let assumptions = DataFrame::new(
            proof.len(),
            vec![
                Series::new("proof".into(), proof).into(),
                Series::new("position".into(), position).into(),
                text_col("text", assumption),
            ],
        )?;
        let frames = ConceptFrames::new()
            .with(LOGIC, GDSDataFrame::new(one))
            .with(ADMITTED, GDSDataFrame::new(admitted))
            .with(EDGES, GDSDataFrame::new(edges))
            .with(REFUSED, GDSDataFrame::new(refusals))
            .with(FORMULAS, GDSDataFrame::new(formulas))
            .with(PROOFS, GDSDataFrame::new(proof_frame))
            .with(ASSUMPTIONS, GDSDataFrame::new(assumptions));
        Self::check(&frames)?;
        Ok(frames)
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        let get = |name: &str| frames.get(name).expect("checked");
        let need = |value: Option<String>, what: &str| value.ok_or_else(|| refused(format!("a null {what}")));
        let in_order = |positions: Vec<Option<u64>>, frame: &str| -> Result<(), FrameError> {
            for (row, position) in positions.iter().enumerate() {
                if *position != Some(row as u64) {
                    return Err(refused(format!(
                        "`{frame}` row {row} is position {position:?}: the rows are not in order from 0"
                    )));
                }
            }
            Ok(())
        };

        let one = get(LOGIC);
        if one.row_count() != 1 {
            return Err(refused(format!("`{LOGIC}` has {} rows, not one", one.row_count())));
        }
        let first = |column: &str| need(strings(one, column)?.remove(0), column);
        let (beginning, end, logic) = (first("beginning")?, first("end")?, first("fingerprint")?);

        let admitted_frame = get(ADMITTED);
        in_order(u64s(admitted_frame, "position")?, ADMITTED)?;
        let admitted = strings(admitted_frame, "module")?
            .into_iter()
            .map(|m| need(m, "module"))
            .collect::<Result<Vec<_>, _>>()?;

        let edge_frame = get(EDGES);
        let edges = strings(edge_frame, "module")?
            .into_iter()
            .zip(strings(edge_frame, "needs")?)
            .map(|(a, b)| Ok((need(a, "module")?, need(b, "needs")?)))
            .collect::<Result<Vec<_>, FrameError>>()?;

        let refusal_frame = get(REFUSED);
        let refusals = strings(refusal_frame, "module")?
            .into_iter()
            .zip(strings(refusal_frame, "reason")?)
            .zip(strings(refusal_frame, "ground")?)
            .map(|((a, b), c)| Ok((need(a, "module")?, need(b, "reason")?, need(c, "ground")?)))
            .collect::<Result<Vec<_>, FrameError>>()?;

        let formula_frame = get(FORMULAS);
        in_order(u64s(formula_frame, "position")?, FORMULAS)?;
        let (kinds, texts, sources) = (
            strings(formula_frame, "kind")?,
            strings(formula_frame, "text")?,
            strings(formula_frame, "source")?,
        );
        let mut formulas = Vec::with_capacity(kinds.len());
        for row in 0..kinds.len() {
            let kind = need(kinds[row].clone(), "kind")?;
            let kind = ProgramFeatureKind::parse(&kind)
                .ok_or_else(|| refused(format!("`{kind}` is not a kind of formula")))?;
            formulas.push(Formula::new(kind, need(texts[row].clone(), "text")?, need(sources[row].clone(), "source")?));
        }

        let mut assumptions: BTreeMap<u64, Vec<(u64, String)>> = BTreeMap::new();
        let assumption_frame = get(ASSUMPTIONS);
        let (owner, at, text) = (
            u64s(assumption_frame, "proof")?,
            u64s(assumption_frame, "position")?,
            strings(assumption_frame, "text")?,
        );
        for row in 0..owner.len() {
            let (Some(owner), Some(at)) = (owner[row], at[row]) else {
                return Err(refused(format!("`{ASSUMPTIONS}` has a null in row {row}")));
            };
            assumptions.entry(owner).or_default().push((at, need(text[row].clone(), "text")?));
        }

        let proof_frame = get(PROOFS);
        in_order(u64s(proof_frame, "position")?, PROOFS)?;
        let (layers, guidelines, goals, calculi) = (
            strings(proof_frame, "layer")?,
            strings(proof_frame, "guideline")?,
            strings(proof_frame, "goal")?,
            strings(proof_frame, "calculus")?,
        );
        let (disjoint, proved, premises, counts, traces) = (
            bools(proof_frame, "disjoint")?,
            bools(proof_frame, "proved")?,
            strings(proof_frame, "premises")?,
            u64s(proof_frame, "premise_count")?,
            strings(proof_frame, "trace")?,
        );
        let mut proofs = Vec::with_capacity(layers.len());
        for row in 0..layers.len() {
            let calculus = need(calculi[row].clone(), "calculus")?;
            let calculus = Calculus::parse(&calculus)
                .ok_or_else(|| refused(format!("`{calculus}` is not a calculus")))?;
            let mut own = assumptions.remove(&(row as u64)).unwrap_or_default();
            own.sort_by_key(|(at, _)| *at);
            if own.iter().enumerate().any(|(i, (at, _))| *at != i as u64) {
                return Err(refused(format!("proof {row}: the assumptions are not in order from 0")));
            }
            proofs.push(ProofTrace {
                layer: need(layers[row].clone(), "layer")?,
                guideline: need(guidelines[row].clone(), "guideline")?,
                goal: need(goals[row].clone(), "goal")?,
                assumptions: own.into_iter().map(|(_, t)| t).collect(),
                disjoint: disjoint[row].ok_or_else(|| refused("`disjoint` is null"))?,
                calculus,
                proved: proved[row].ok_or_else(|| refused("`proved` is null"))?,
                premises: need(premises[row].clone(), "premises")?,
                premise_count: counts[row].ok_or_else(|| refused("`premise_count` is null"))? as usize,
                trace: need(traces[row].clone(), "trace")?,
            });
        }
        if let Some(stray) = assumptions.keys().next() {
            return Err(refused(format!("`{ASSUMPTIONS}` has assumptions for proof {stray}, which is not a proof")));
        }
        Ok(Self {
            beginning,
            end,
            logic,
            admitted,
            edges,
            refused: refusals,
            formulas,
            proofs,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn logic() -> LogicFrames {
        let proof = |goal: &str, proved: bool, assumptions: &[&str]| ProofTrace {
            layer: "pos".to_string(),
            guideline: "pos@abcdef012345".to_string(),
            goal: goal.to_string(),
            assumptions: assumptions.iter().map(|a| a.to_string()).collect(),
            disjoint: true,
            calculus: Calculus::Resolution,
            proved,
            premises: "00ff".to_string(),
            premise_count: 24,
            trace: "[Atom] NN(t)\n  CLOSED".to_string(),
        };
        LogicFrames {
            beginning: "b0".to_string(),
            end: "e0".to_string(),
            logic: "l0".to_string(),
            admitted: vec!["tagger".to_string(), "parser".to_string()],
            edges: vec![("parser".to_string(), "tagger".to_string())],
            refused: vec![("ghost".to_string(), "unprovided".to_string(), "nothing provides `pos`".to_string())],
            formulas: vec![
                Formula::new(ProgramFeatureKind::Judgment, "all x.(NN(x) -> word(x))", "test"),
                Formula::new(ProgramFeatureKind::Concept, "exists x.N(x)", "test"),
            ],
            proofs: vec![proof("all x.(NN(x) -> word(x))", true, &[]), proof("exists x.N(x)", false, &["P(c)", "Q(c)"])],
        }
    }

    fn with(frames: &ConceptFrames, name: &str, replacement: GDSDataFrame) -> ConceptFrames {
        let mut out = ConceptFrames::new();
        for (existing, frame) in frames.iter() {
            out = out.with(existing, if existing == name { replacement.clone() } else { frame.clone() });
        }
        out
    }

    #[test]
    fn the_logic_its_formulas_and_its_proofs_round_trip_through_seven_frames() {
        let before = logic();
        let frames = before.to_frames().expect("frames");
        assert_eq!(frames.names().count(), 7);
        let after = LogicFrames::from_frames(&frames).expect("read back");
        assert_eq!(after, before);
        assert_eq!(after.fingerprint().unwrap(), before.fingerprint().unwrap());
        // A changed verdict is another fingerprint.
        let mut other = logic();
        other.proofs[1].proved = true;
        assert_ne!(other.fingerprint().unwrap(), before.fingerprint().unwrap());
        // Nothing at all is still frames.
        let bare = LogicFrames {
            admitted: vec![],
            edges: vec![],
            refused: vec![],
            formulas: vec![],
            proofs: vec![],
            ..logic()
        };
        assert_eq!(LogicFrames::from_frames(&bare.to_frames().unwrap()).unwrap(), bare);
    }

    #[test]
    fn frames_that_say_something_the_logic_refuses_are_refused_with_their_ground() {
        let frames = logic().to_frames().expect("frames");
        let refusal = |frames: &ConceptFrames| match LogicFrames::from_frames(frames) {
            Err(FrameError::Refused { ground, .. }) => ground,
            other => panic!("expected a refusal, got {other:?}"),
        };
        let set = |frame: &str, column: &str, value: &str| {
            with(&frames, frame, frames.get(frame).unwrap().with_columns(&[crate::collections::dataframe::lit(value).alias(column)]).unwrap())
        };
        assert!(refusal(&set("logic_formulas", "kind", "poem")).contains("`poem` is not a kind of formula"));
        assert!(refusal(&set("logic_proofs", "calculus", "oracle")).contains("`oracle` is not a calculus"));

        // An assumption for a proof that is not there.
        let assumptions = frames.get("logic_assumptions").unwrap();
        let stray = assumptions
            .with_columns(&[crate::collections::dataframe::lit(9).cast(DataType::UInt64).alias("proof")])
            .unwrap();
        assert!(refusal(&with(&frames, "logic_assumptions", stray)).contains("which is not a proof"));

        // A proof out of order.
        let proofs = frames.get("logic_proofs").unwrap();
        let shifted = proofs
            .with_columns(&[(crate::collections::dataframe::col("position") + crate::collections::dataframe::lit(1).cast(DataType::UInt64)).alias("position")])
            .unwrap();
        assert!(refusal(&with(&frames, "logic_proofs", shifted)).contains("not in order from 0"));
    }
}
