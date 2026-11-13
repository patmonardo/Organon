//! The Logic as frames: its Concept driver for the `lf` Frame.
//!
//! What the Logic keeps at a stage (the outcome of admitting the Language modules, the formulas, and the proofs of them) is written as DataFrames and
//! rebuilt from them, with no other format:
//!
//! | frame | what it is |
//! |---|---|
//! | `logic` | one row: `fingerprint` (the Logic's own) |
//! | `admitted` | the modules admitted, in dependency order: `position`, `module` |
//! | `edges` | the typed edges among them, as `(node, above)`: a module and the module it needs |
//! | `refused` | the modules refused: `module`, `reason`, `ground` |
//! | `formulas` | the formulas: `position`, `kind`, `text`, `source` |
//! | `proofs` | the attempts to prove a formula from a layer: `position`, `layer`, `guideline`, `goal`, `calculus`, `disjoint`, `proved`, `premises`, `premise_count`, `trace` |
//! | `assumptions` | the extra assumptions of a proof: `proof`, `position`, `text` |
//!
//! The admission outcome (admitted, edges, refused, fingerprint) is *derived* from the Language modules by admitting them again; it is stored so that
//! reading back can compare the two, and a stored outcome that the modules do not give is refused by the caller. Here, reading back checks the
//! frames: positions in order, kinds and calculi that are kinds and calculi, assumptions of a proof that is there.

use std::collections::BTreeMap;

use crate::collections::dataframe::pl::DataType;
use crate::collections::dataset::core::frame::{ConceptDriver, ConceptFrames, FrameError, FrameSchema};
use crate::collections::dataset::core::table::Table;
use crate::collections::dataset::logic::{Calculus, Formula, ProofTrace};
use crate::form::program::ProgramFeatureKind;

/// What the `lf` Frame's Logic Concept holds at a stage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogicFrames {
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
const ADMITTED: &str = "admitted";
const EDGES: &str = "edges";
const REFUSED: &str = "refused";
const FORMULAS: &str = "formulas";
const PROOFS: &str = "proofs";
const ASSUMPTIONS: &str = "assumptions";

impl ConceptDriver for LogicFrames {
    const CONCEPT: &'static str = "logic";

    fn schemas() -> Vec<FrameSchema> {
        let text = || DataType::String;
        vec![
            FrameSchema::closed(LOGIC, [("fingerprint", text())]),
            FrameSchema::closed(ADMITTED, [("position", DataType::UInt64), ("module", text())]),
            FrameSchema::closed(EDGES, [("node", text()), ("above", text())]),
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
        let c = Self::CONCEPT;
        let proofs = &self.proofs;
        let (mut owner, mut position, mut assumption) = (vec![], vec![], vec![]);
        for (at, proof) in proofs.iter().enumerate() {
            for (i, text) in proof.assumptions.iter().enumerate() {
                owner.push(at as u64);
                position.push(i as u64);
                assumption.push(text.clone());
            }
        }
        Ok(ConceptFrames::new()
            .with(LOGIC, Table::new(c).text("fingerprint", [self.logic.clone()]).build()?)
            .with(
                ADMITTED,
                Table::new(c)
                    .positions("position", self.admitted.len())
                    .text("module", self.admitted.iter().cloned())
                    .build()?,
            )
            .with(
                EDGES,
                Table::new(c)
                    .text("node", self.edges.iter().map(|e| e.0.clone()))
                    .text("above", self.edges.iter().map(|e| e.1.clone()))
                    .build()?,
            )
            .with(
                REFUSED,
                Table::new(c)
                    .text("module", self.refused.iter().map(|r| r.0.clone()))
                    .text("reason", self.refused.iter().map(|r| r.1.clone()))
                    .text("ground", self.refused.iter().map(|r| r.2.clone()))
                    .build()?,
            )
            .with(
                FORMULAS,
                Table::new(c)
                    .positions("position", self.formulas.len())
                    .text("kind", self.formulas.iter().map(|f| f.kind.as_str()))
                    .text("text", self.formulas.iter().map(|f| f.text.clone()))
                    .text("source", self.formulas.iter().map(|f| f.source.clone()))
                    .build()?,
            )
            .with(
                PROOFS,
                Table::new(c)
                    .positions("position", proofs.len())
                    .text("layer", proofs.iter().map(|p| p.layer.clone()))
                    .text("guideline", proofs.iter().map(|p| p.guideline.clone()))
                    .text("goal", proofs.iter().map(|p| p.goal.clone()))
                    .text("calculus", proofs.iter().map(|p| p.calculus.as_str()))
                    .bool("disjoint", proofs.iter().map(|p| p.disjoint).collect())
                    .bool("proved", proofs.iter().map(|p| p.proved).collect())
                    .text("premises", proofs.iter().map(|p| p.premises.clone()))
                    .u64("premise_count", proofs.iter().map(|p| p.premise_count as u64).collect())
                    .text("trace", proofs.iter().map(|p| p.trace.clone()))
                    .build()?,
            )
            .with(
                ASSUMPTIONS,
                Table::new(c)
                    .u64("proof", owner)
                    .u64("position", position)
                    .text("text", assumption)
                    .build()?,
            ))
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        let c = Self::CONCEPT;

        let header = frames.rows(c, LOGIC)?;
        header.one()?;
        let logic = header.text("fingerprint")?.remove(0);

        let admitted = frames.rows(c, ADMITTED)?;
        admitted.in_order("position")?;
        let edges = frames.rows(c, EDGES)?.text_pairs("node", "above")?;

        let refusals = frames.rows(c, REFUSED)?;
        let refused = refusals
            .text("module")?
            .into_iter()
            .zip(refusals.text("reason")?)
            .zip(refusals.text("ground")?)
            .map(|((module, reason), ground)| (module, reason, ground))
            .collect();

        let formula_rows = frames.rows(c, FORMULAS)?;
        formula_rows.in_order("position")?;
        let mut formulas = Vec::new();
        for ((kind, text), source) in formula_rows
            .text("kind")?
            .into_iter()
            .zip(formula_rows.text("text")?)
            .zip(formula_rows.text("source")?)
        {
            let kind = ProgramFeatureKind::parse(&kind)
                .ok_or_else(|| FrameError::refused(c, format!("`{kind}` is not a kind of formula")))?;
            formulas.push(Formula::new(kind, text, source));
        }

        let assumption_rows = frames.rows(c, ASSUMPTIONS)?;
        let mut assumptions: BTreeMap<u64, Vec<(u64, String)>> = BTreeMap::new();
        for ((owner, at), text) in assumption_rows
            .u64("proof")?
            .into_iter()
            .zip(assumption_rows.u64("position")?)
            .zip(assumption_rows.text("text")?)
        {
            assumptions.entry(owner).or_default().push((at, text));
        }

        let proof_rows = frames.rows(c, PROOFS)?;
        proof_rows.in_order("position")?;
        let (layers, guidelines, goals, calculi) = (
            proof_rows.text("layer")?,
            proof_rows.text("guideline")?,
            proof_rows.text("goal")?,
            proof_rows.text("calculus")?,
        );
        let (disjoint, proved, premises, counts, traces) = (
            proof_rows.bool("disjoint")?,
            proof_rows.bool("proved")?,
            proof_rows.text("premises")?,
            proof_rows.u64("premise_count")?,
            proof_rows.text("trace")?,
        );
        let mut proofs = Vec::with_capacity(layers.len());
        for row in 0..layers.len() {
            let calculus = Calculus::parse(&calculi[row])
                .ok_or_else(|| FrameError::refused(c, format!("`{}` is not a calculus", calculi[row])))?;
            let mut own = assumptions.remove(&(row as u64)).unwrap_or_default();
            own.sort_by_key(|(at, _)| *at);
            if own.iter().enumerate().any(|(i, (at, _))| *at != i as u64) {
                return Err(FrameError::refused(c, format!("proof {row}: the assumptions are not in order from 0")));
            }
            proofs.push(ProofTrace {
                layer: layers[row].clone(),
                guideline: guidelines[row].clone(),
                goal: goals[row].clone(),
                assumptions: own.into_iter().map(|(_, text)| text).collect(),
                disjoint: disjoint[row],
                calculus,
                proved: proved[row],
                premises: premises[row].clone(),
                premise_count: counts[row] as usize,
                trace: traces[row].clone(),
            });
        }
        if let Some(stray) = assumptions.keys().next() {
            return Err(FrameError::refused(c, format!("`{ASSUMPTIONS}` has assumptions for proof {stray}, which is not a proof")));
        }
        Ok(Self {
            logic,
            admitted: admitted.text("module")?,
            edges,
            refused,
            formulas,
            proofs,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::{col, lit};
    use crate::collections::dataset::core::frame::testing::{refusal, round_trip};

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

    #[test]
    fn the_logic_its_formulas_and_its_proofs_round_trip_through_seven_frames() {
        let before = logic();
        assert_eq!(before.frames().expect("frames").names().count(), 7);
        assert_eq!(round_trip(&before), before);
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
        assert_eq!(round_trip(&bare), bare);
    }

    #[test]
    fn frames_that_say_something_the_logic_refuses_are_refused_with_their_ground() {
        let frames = logic().frames().expect("frames");
        let set = |frame: &str, edit: crate::collections::dataframe::GDSExpr| {
            frames.replacing(frame, frames.get(frame).unwrap().with_columns(&[edit]).unwrap())
        };
        assert!(refusal::<LogicFrames>(&set("formulas", lit("poem").alias("kind"))).contains("`poem` is not a kind of formula"));
        assert!(refusal::<LogicFrames>(&set("proofs", lit("oracle").alias("calculus"))).contains("`oracle` is not a calculus"));

        // An assumption for a proof that is not there, and a proof out of order.
        let stray = set("assumptions", lit(9).cast(DataType::UInt64).alias("proof"));
        assert!(refusal::<LogicFrames>(&stray).contains("which is not a proof"));
        let shifted = set("proofs", (col("position") + lit(1).cast(DataType::UInt64)).alias("position"));
        assert!(refusal::<LogicFrames>(&shifted).contains("not in order from 0"));
    }
}
