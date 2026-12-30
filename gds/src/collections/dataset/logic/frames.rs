//! The Logic as frames: its Concept driver for the `lf` Frame.
//!
//! What the Logic keeps at a stage (the outcome of admitting the Language modules, the formulas, and the proofs of them) is written as DataFrames and
//! rebuilt from them, with no other format:
//!
//! | frame | what it is |
//! |---|---|
//! | `logic_spec` | local ID, admission and its Corpus, with the result fingerprint |
//! | `theory` | one provisional Theory per Logic: `id`, `logic_id`, `formula_count` |
//! | `admitted` | the modules admitted, in dependency order: `position`, `module` |
//! | `edges` | the typed edges among them, as `(node, above)`: a module and the module it needs |
//! | `refused` | the modules refused: `module`, `reason`, `ground` |
//! | `formulas` | the formulas: `theory_id`, `position`, `kind`, `text`, `source` |
//! | `proofs` | the attempts to prove a formula from a layer: `position`, `layer`, `guideline`, `goal`, `calculus`, `disjoint`, `proved`, `premises`, `premise_count`, `trace` |
//! | `assumptions` | the extra assumptions of a proof: `proof`, `position`, `text` |
//!
//! The admission outcome (admitted, edges, refused, fingerprint) is *derived* from the Language modules by admitting them again; it is stored so that
//! reading back can compare the two, and a stored outcome that the modules do not give is refused by the caller. Here, reading back checks the
//! frames: positions in order, kinds and calculi that are kinds and calculi, assumptions of a proof that is there.

use std::collections::BTreeMap;

use crate::collections::dataset::core::idea::{Moment, Triad};
use crate::collections::dataframe::pl::DataType;
use crate::collections::dataset::base_frame::BaseFrame;
use crate::collections::dataset::core::frame::{ConceptDriver, ConceptFrames, FrameError, FrameSchema};
use crate::collections::dataset::core::table::Table;
use crate::collections::dataset::logic::{Calculus, Formula, LogicAdmission, LogicSpec, ProofTrace};
use crate::form::program::ProgramFeatureKind;

const SPEC: &str = "logic_spec";
const THEORY: &str = "theory";
const ADMITTED: &str = "admitted";
const EDGES: &str = "edges";
const REFUSED: &str = "refused";
const FORMULAS: &str = "formulas";
const PROOFS: &str = "proofs";
const ASSUMPTIONS: &str = "assumptions";

/// What the `lf` Frame's Logic Concept holds at a stage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogicFrames {
    pub spec: LogicSpec,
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

impl LogicFrames {
    /// The recorded formulas form one local collection, even before parsing or proof.
    pub fn theory_id(&self) -> String {
        Self::theory_id_for(&self.spec)
    }

    fn theory_id_for(spec: &LogicSpec) -> String {
        format!("{}/theory", spec.id())
    }

    /// The LogicFrame retains formulas, proof attempts and refusals alongside
    /// its Logic member; snapshot those records without repeating admission.
    pub fn of(
        logic: &crate::collections::dataset::logic::Logic,
        refused: &[crate::collections::dataset::logic::ModuleRefusal],
        formulas: Vec<Formula>,
        proofs: Vec<ProofTrace>,
    ) -> Self {
        Self {
            spec: logic.spec().clone(),
            logic: logic.fingerprint(),
            admitted: logic.modules().iter().map(|m| m.id().to_string()).collect(),
            edges: logic.dag().edges(),
            refused: refused
                .iter()
                .map(|r| (r.module.clone(), r.reason.as_str().into(), r.ground.clone()))
                .collect(),
            formulas,
            proofs,
        }
    }
}

impl LogicAdmission {
    /// Inspect admission refusals using the same table as the stored Logic record.
    pub fn refusals_frame(&self) -> Result<BaseFrame, FrameError> {
        refusal_table(self.refused.iter().map(|r| {
            (r.module.as_str(), r.reason.as_str(), r.ground.as_str())
        }))
    }
}

fn refusal_table<'a>(
    rows: impl Iterator<Item = (&'a str, &'a str, &'a str)> + Clone,
) -> Result<BaseFrame, FrameError> {
    Table::new(LogicFrames::COMPONENT)
        .text("module", rows.clone().map(|(module, _, _)| module))
        .text("reason", rows.clone().map(|(_, reason, _)| reason))
        .text("ground", rows.map(|(_, _, ground)| ground))
        .build_base()
}

impl ConceptDriver for LogicFrames {
    const COMPONENT: &'static str = "logic";
    const MOMENTS: Option<Triad<Moment>> = Some(Triad {
        a: Moment::new(
            "Which theory and formulas belong to this Logic?",
            &[SPEC, THEORY, FORMULAS],
        ),
        u: Moment::new("Which modules were admitted or refused?", &[ADMITTED, REFUSED]),
        m: Moment::new(
            "Which assumptions and dependencies support each proof attempt?",
            &[EDGES, PROOFS, ASSUMPTIONS],
        ),
    });
    const SPEC_TABLE: Option<&'static str> = Some(SPEC);

    fn schemas() -> Vec<FrameSchema> {
        let text = || DataType::String;
        vec![
            FrameSchema::closed(SPEC, [
                ("id", text()), ("admission", text()), ("corpus_id", text()), ("fingerprint", text()),
            ]),
            FrameSchema::closed(THEORY, [
                ("id", text()), ("logic_id", text()), ("formula_count", DataType::UInt64),
            ]),
            FrameSchema::closed(ADMITTED, [("position", DataType::UInt64), ("module", text())]),
            FrameSchema::closed(EDGES, [("node", text()), ("above", text())]),
            FrameSchema::closed(
                REFUSED,
                [("module", text()), ("reason", text()), ("ground", text())],
            ),
            FrameSchema::closed(
                FORMULAS,
                [
                    ("theory_id", text()),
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
        let c = Self::COMPONENT;
        let proofs = &self.proofs;
        let theory_id = self.theory_id();
        let (mut owner, mut position, mut assumption) = (vec![], vec![], vec![]);
        for (at, proof) in proofs.iter().enumerate() {
            for (i, text) in proof.assumptions.iter().enumerate() {
                owner.push(at as u64);
                position.push(i as u64);
                assumption.push(text.clone());
            }
        }
        Ok(ConceptFrames::new()
            .with_base(
                SPEC,
                Table::new(c)
                    .text("id", [self.spec.id()])
                    .text("admission", [match self.spec {
                        LogicSpec::Dependencies => "dependencies",
                        LogicSpec::OverCorpus { .. } => "over_corpus",
                    }])
                    .opt_text("corpus_id", vec![self.spec.corpus_id().map(str::to_owned)])
                    .text("fingerprint", [self.logic.clone()])
                    .build_base()?,
            )
            .with_base(
                THEORY,
                Table::new(c)
                    .text("id", [&theory_id])
                    .text("logic_id", [self.spec.id()])
                    .u64("formula_count", vec![self.formulas.len() as u64])
                    .build_base()?,
            )
            .with_base(
                ADMITTED,
                Table::new(c)
                    .positions("position", self.admitted.len())
                    .text("module", self.admitted.iter().cloned())
                    .build_base()?,
            )
            .with_base(
                EDGES,
                Table::new(c)
                    .text("node", self.edges.iter().map(|e| e.0.clone()))
                    .text("above", self.edges.iter().map(|e| e.1.clone()))
                    .build_base()?,
            )
            .with_base(
                REFUSED,
                refusal_table(self.refused.iter().map(|(module, reason, ground)| {
                    (module.as_str(), reason.as_str(), ground.as_str())
                }))?,
            )
            .with_base(
                FORMULAS,
                Table::new(c)
                    .text("theory_id", self.formulas.iter().map(|_| &theory_id))
                    .positions("position", self.formulas.len())
                    .text("kind", self.formulas.iter().map(|f| f.kind.as_str()))
                    .text("text", self.formulas.iter().map(|f| f.text.clone()))
                    .text("source", self.formulas.iter().map(|f| f.source.clone()))
                    .build_base()?,
            )
            .with_base(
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
                    .build_base()?,
            )
            .with_base(
                ASSUMPTIONS,
                Table::new(c)
                    .u64("proof", owner)
                    .u64("position", position)
                    .text("text", assumption)
                    .build_base()?,
            ))
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        let c = Self::COMPONENT;

        let header = frames.rows(c, SPEC)?;
        header.one()?;
        let spec = match (
            header.text("admission")?[0].as_str(),
            header.opt_text("corpus_id")?.remove(0),
        ) {
            ("dependencies", None) => LogicSpec::Dependencies,
            ("over_corpus", Some(corpus_id)) if !corpus_id.trim().is_empty() => {
                LogicSpec::OverCorpus { corpus_id }
            }
            _ => return Err(FrameError::refused(c, "inconsistent LogicSpec admission and corpus_id")),
        };
        let logic_id = spec.id();
        if header.text("id")?[0] != logic_id {
            return Err(FrameError::refused(c, "LogicSpec ID disagrees with its admission basis"));
        }
        let logic = header.text("fingerprint")?.remove(0);

        let theory = frames.rows(c, THEORY)?;
        theory.one()?;
        let theory_id = Self::theory_id_for(&spec);
        if theory.text("logic_id")?[0] != logic_id || theory.text("id")?[0] != theory_id {
            return Err(FrameError::refused(c, "Theory does not belong to this LogicSpec"));
        }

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
        if theory.u64("formula_count")?[0] != formula_rows.len() as u64 {
            return Err(FrameError::refused(c, "Theory formula_count disagrees with formulas"));
        }
        if formula_rows.text("theory_id")?.iter().any(|id| id != &theory_id) {
            return Err(FrameError::refused(c, "formula references an unknown Theory"));
        }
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
            spec,
            logic,
            admitted: admitted.text("module")?,
            edges,
            refused,
            formulas,
            proofs,
        })
    }

    /// Inspect recorded judgments. This checks their representation and graph
    /// references, not their truth: admission/replay need their external inputs.
    fn graph_sources(
        frames: &ConceptFrames,
        view: &str,
    ) -> Result<crate::collections::dataset::base_frame::graph_source::GraphSources, FrameError>
    {
        let include_evidence = match view {
            "judgments" => false,
            "proof_evidence" => true,
            _ => return Err(FrameError::refused(
                Self::COMPONENT,
                format!("unknown graph view `{view}`"),
            )),
        };
        judgments_graph(Self::from_frames(frames)?, include_evidence)
    }
}

#[derive(Default)]
struct JudgmentNode {
    id: String,
    label: &'static str,
    text: BTreeMap<&'static str, String>,
    position: Option<u64>,
    premise_count: Option<u64>,
    proved: Option<bool>,
    disjoint: Option<bool>,
    gave_up: Option<bool>,
}

impl JudgmentNode {
    fn new(id: impl Into<String>, label: &'static str) -> Self {
        Self {
            id: id.into(),
            label,
            ..Self::default()
        }
    }
}

fn judgments_graph(
    record: LogicFrames,
    include_evidence: bool,
) -> Result<crate::collections::dataset::base_frame::graph_source::GraphSources, FrameError> {
    use crate::collections::dataset::base_frame::graph_source::{
        GraphSources, LinkSource, NodeSource,
    };
    let c = LogicFrames::COMPONENT;
    let refused = |message| FrameError::refused(c, message);
    let mut root = JudgmentNode::new("logic", "Logic");
    root.text.insert("fingerprint", record.logic);
    let mut nodes = vec![root];
    let mut links = Vec::<(String, &'static str, String)>::new();
    let mut admitted = BTreeMap::new();
    for (position, module) in record.admitted.into_iter().enumerate() {
        let id = format!("admitted:{position}");
        let mut node = JudgmentNode::new(id.clone(), "ModuleJudgment");
        node.text
            .extend([("name", module.clone()), ("status", "admitted".into())]);
        node.position = Some(position as u64);
        if admitted.insert(module.clone(), id.clone()).is_some() {
            return Err(refused(format!("module `{module}` is admitted twice")));
        }
        nodes.push(node);
        links.push(("logic".into(), "HAS_JUDGMENT", id));
    }
    for (module, dependency) in record.edges {
        let source = admitted
            .get(&module)
            .ok_or_else(|| refused(format!("edge names unadmitted module `{module}`")))?;
        let target = admitted
            .get(&dependency)
            .ok_or_else(|| refused(format!("edge names unadmitted module `{dependency}`")))?;
        links.push((source.clone(), "DEPENDS_ON", target.clone()));
    }
    for (position, (module, reason, ground)) in record.refused.into_iter().enumerate() {
        let id = format!("refused:{position}");
        let mut node = JudgmentNode::new(id.clone(), "ModuleJudgment");
        node.text.extend([
            ("name", module),
            ("status", "refused".into()),
            ("reason", reason),
            ("ground", ground),
        ]);
        node.position = Some(position as u64);
        nodes.push(node);
        links.push(("logic".into(), "HAS_JUDGMENT", id));
    }
    for (position, formula) in record.formulas.into_iter().enumerate() {
        let id = format!("formula:{position}");
        let mut node = JudgmentNode::new(id.clone(), "Formula");
        node.text.extend([
            ("kind", formula.kind.as_str().into()),
            ("text", formula.text),
            ("source", formula.source),
        ]);
        node.position = Some(position as u64);
        nodes.push(node);
        links.push(("logic".into(), "HAS_FORMULA", id));
    }
    let mut bases = BTreeMap::new();
    for (position, proof) in record.proofs.into_iter().enumerate() {
        let id = format!("proof:{position}");
        let mut node = JudgmentNode::new(id.clone(), "ProofAttempt");
        if include_evidence {
            node.gave_up = Some(proof.gave_up());
            let basis_key = (
                proof.layer.clone(),
                proof.guideline.clone(),
                proof.disjoint,
                proof.premises.clone(),
                proof.premise_count,
            );
            let candidate = format!("premise-basis:{position}");
            let basis = bases.entry(basis_key).or_insert_with(|| {
                let mut basis = JudgmentNode::new(candidate.clone(), "PremiseBasis");
                basis.text.extend([
                    ("layer", proof.layer.clone()),
                    ("guideline", proof.guideline.clone()),
                    ("premises", proof.premises.clone()),
                ]);
                basis.disjoint = Some(proof.disjoint);
                basis.premise_count = Some(proof.premise_count as u64);
                nodes.push(basis);
                candidate
            });
            links.push((id.clone(), "USES_PREMISES", basis.clone()));
            // These are occurrences in the stored prover text, in its original order.
            for (at, line) in proof.trace.lines().enumerate() {
                let line_id = format!("{id}:trace:{at}");
                let mut line_node = JudgmentNode::new(line_id.clone(), "TraceLine");
                line_node.text.insert("text", line.to_owned());
                line_node.position = Some(at as u64);
                nodes.push(line_node);
                links.push((id.clone(), "HAS_TRACE_LINE", line_id));
            }
        }
        node.text.extend([
            ("goal", proof.goal),
            ("layer", proof.layer),
            ("guideline", proof.guideline),
            ("calculus", proof.calculus.as_str().into()),
            ("premises", proof.premises),
            ("trace", proof.trace),
        ]);
        node.position = Some(position as u64);
        node.proved = Some(proof.proved);
        node.disjoint = Some(proof.disjoint);
        node.premise_count = Some(proof.premise_count as u64);
        nodes.push(node);
        links.push(("logic".into(), "HAS_PROOF", id.clone()));
        for (at, assumption) in proof.assumptions.into_iter().enumerate() {
            let assumption_id = format!("{id}:assumption:{at}");
            let mut node = JudgmentNode::new(assumption_id.clone(), "Assumption");
            node.text.insert("text", assumption);
            node.position = Some(at as u64);
            nodes.push(node);
            links.push((id.clone(), "ASSUMES", assumption_id));
        }
    }
    let mut table = Table::new(c)
        .text("id", nodes.iter().map(|n| n.id.clone()))
        .text("label", nodes.iter().map(|n| n.label))
        .opt_u64("position", nodes.iter().map(|n| n.position).collect())
        .opt_u64(
            "premise_count",
            nodes.iter().map(|n| n.premise_count).collect(),
        )
        .opt_bool("proved", nodes.iter().map(|n| n.proved).collect())
        .opt_bool("disjoint", nodes.iter().map(|n| n.disjoint).collect());
    if include_evidence {
        table = table.opt_bool("gave_up", nodes.iter().map(|n| n.gave_up).collect());
    }
    for property in [
        "fingerprint",
        "name",
        "status",
        "reason",
        "ground",
        "kind",
        "text",
        "source",
        "goal",
        "layer",
        "guideline",
        "calculus",
        "premises",
        "trace",
    ] {
        table = table.opt_text(
            property,
            nodes
                .iter()
                .map(|n| n.text.get(property).cloned())
                .collect(),
        );
    }
    let nodes = table.build()?;
    let links = Table::new(c)
        .text("id", (0..links.len()).map(|i| format!("link:{i}")))
        .text("source", links.iter().map(|l| l.0.clone()))
        .text("kind", links.iter().map(|l| l.1))
        .text("target", links.iter().map(|l| l.2.clone()))
        .build()?;
    Ok(GraphSources::new(
        NodeSource::from_lazy(nodes.lazy())?,
        LinkSource::from_lazy(links.lazy())?,
    ))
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
            spec: LogicSpec::Dependencies,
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
    fn judgment_graph_preserves_admission_refusal_and_dependency_order() {
        use crate::collections::dataset::dsl::functions::graph::{
            gql_col, matching, node, outgoing,
        };
        let before = logic();
        let frames = before.frames().unwrap();
        let fingerprint = frames.fingerprint();
        LogicFrames::graph_sources(&frames, "judgments")
            .unwrap()
            .collect_graph()
            .unwrap();
        let query = crate::gql_return!(matching(node("m").with_label("ModuleJudgment"), [
            outgoing("r", node("d")).with_type("DEPENDS_ON"),
        ]); m.name as module, d.name as dependency);
        let result = frames
            .query::<LogicFrames>("judgments", query, None)
            .unwrap();
        let rows = crate::collections::dataset::core::table::Rows::of(
            "logic",
            "result",
            result.dataframe(),
        );
        assert_eq!(rows.text("module").unwrap(), ["parser"]);
        assert_eq!(rows.text("dependency").unwrap(), ["tagger"]);
        let query = crate::gql_return!(matching(node("m").with_label("ModuleJudgment"), [])
            .where_expr(gql_col("m", "status").eq(lit("refused")));
            m.name as module, m.reason as reason, m.ground as ground);
        assert_eq!(
            frames
                .query::<LogicFrames>("judgments", query, None)
                .unwrap()
                .row_count(),
            1
        );
        assert_eq!(frames.fingerprint(), fingerprint);
        assert_eq!(LogicFrames::from_frames(&frames).unwrap(), before);
    }

    #[test]
    fn judgment_graph_keeps_proof_attempts_and_their_ordered_assumptions() {
        use crate::collections::dataset::dsl::functions::graph::{matching, node, outgoing};
        let frames = logic().frames().unwrap();
        let query = crate::gql_return!(matching(node("p").with_label("ProofAttempt"), [
            outgoing("r", node("a").with_label("Assumption")).with_type("ASSUMES"),
        ]); p.proved as proved, a.position as position, a.text as assumption);
        let result = frames
            .query::<LogicFrames>("judgments", query, None)
            .unwrap();
        let rows = crate::collections::dataset::core::table::Rows::of(
            "logic",
            "result",
            result.dataframe(),
        );
        assert_eq!(rows.bool("proved").unwrap(), [false, false]);
        assert_eq!(rows.u64("position").unwrap(), [0, 1]);
        assert_eq!(rows.text("assumption").unwrap(), ["P(c)", "Q(c)"]);
        let query = crate::gql_return!(matching(node("p").with_label("ProofAttempt"), []); p.goal as goal, p.proved as proved);
        assert_eq!(
            frames
                .query::<LogicFrames>("judgments", query.clone(), None)
                .unwrap()
                .row_count(),
            2
        );
        assert!(frames
            .query::<LogicFrames>("unknown", query.clone(), None)
            .is_err());
        let bad = frames.replacing(
            PROOFS,
            frames
                .get(PROOFS)
                .unwrap()
                .with_columns(&[lit("oracle").alias("calculus")])
                .unwrap(),
        );
        assert!(bad.query::<LogicFrames>("judgments", query, None).is_err());
    }

    #[test]
    fn proof_evidence_keeps_different_basis_settings_and_original_trace_lines() {
        use crate::collections::dataset::core::table::Rows;
        use crate::collections::dataset::dsl::functions::graph::{matching, node, outgoing};

        let mut record = logic();
        record.proofs[1].disjoint = false;
        let frames = record.frames().unwrap();
        LogicFrames::graph_sources(&frames, "proof_evidence")
            .unwrap()
            .collect_graph()
            .unwrap();
        let query = crate::gql_return!(matching(node("b").with_label("PremiseBasis"), []);
            b.id as basis, b.disjoint as disjoint);
        let result = frames.query::<LogicFrames>("proof_evidence", query, None).unwrap();
        assert_eq!(result.row_count(), 2);

        let query = crate::gql_return!(matching(
            node("p").with_label("ProofAttempt").with_property("goal", lit("exists x.N(x)")), [
                outgoing("r", node("line").with_label("TraceLine")).with_type("HAS_TRACE_LINE"),
            ]); line.position as position, line.text as output);
        let result = frames.query::<LogicFrames>("proof_evidence", query, None).unwrap();
        let rows = Rows::of("logic", "result", result.dataframe());
        assert_eq!(rows.u64("position").unwrap(), [0, 1]);
        assert_eq!(rows.text("output").unwrap(), ["[Atom] NN(t)", "  CLOSED"]);
    }

    #[test]
    fn judgment_graph_refuses_dangling_module_edges_and_keeps_empty_logic() {
        let mut record = logic();
        record.edges.push(("ghost".into(), "tagger".into()));
        assert!(LogicFrames::graph_sources(&record.frames().unwrap(), "judgments").is_err());
        record.edges.clear();
        record.admitted.clear();
        record.refused.clear();
        record.formulas.clear();
        record.proofs.clear();
        let graph = LogicFrames::graph_sources(&record.frames().unwrap(), "judgments")
            .unwrap()
            .collect_graph()
            .unwrap();
        assert_eq!(graph.nodes().row_count(), 1);
        assert_eq!(graph.links().row_count(), 0);
    }

    #[test]
    fn the_logic_its_theory_and_its_proofs_round_trip_through_eight_frames() {
        let before = logic();
        assert_eq!(before.frames().expect("frames").names().count(), 8);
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
        assert!(refusal::<LogicFrames>(&set("logic_spec", lit("over_corpus").alias("admission"))).contains("LogicSpec"));
        assert!(refusal::<LogicFrames>(&set(SPEC, lit("other").alias("id"))).contains("LogicSpec ID"));
        assert!(refusal::<LogicFrames>(&set(THEORY, lit("other").alias("logic_id"))).contains("Theory"));
        assert!(refusal::<LogicFrames>(&set(THEORY, lit("other").alias("id"))).contains("Theory"));
        assert!(refusal::<LogicFrames>(&set(THEORY, lit(0u64).alias("formula_count"))).contains("formula_count"));
        assert!(refusal::<LogicFrames>(&set(FORMULAS, lit("other").alias("theory_id"))).contains("unknown Theory"));
        assert!(refusal::<LogicFrames>(&set("formulas", lit("poem").alias("kind"))).contains("`poem` is not a kind of formula"));
        assert!(refusal::<LogicFrames>(&set("proofs", lit("oracle").alias("calculus"))).contains("`oracle` is not a calculus"));

        // An assumption for a proof that is not there, and a proof out of order.
        let stray = set("assumptions", lit(9).cast(DataType::UInt64).alias("proof"));
        assert!(refusal::<LogicFrames>(&stray).contains("which is not a proof"));
        let shifted = set("proofs", (col("position") + lit(1).cast(DataType::UInt64)).alias("position"));
        assert!(refusal::<LogicFrames>(&shifted).contains("not in order from 0"));
    }
}
