//! Read-only inspection of a realized BaseFrame–MetaFrame stage.
//!
//! BaseFrame retains Node/Link/Path realization. MetaFrame retains the
//! Model/Feature/Plan determination. This borrowed view observes both and the
//! recorded decisions; it does not create another Frame or execute a plan.
use std::fmt;

use super::{MetaFrame, MetaFrameMaterialization};
use crate::collections::dataset::{
    base_frame::BaseFrame,
    plan::{Admission, PlanSource},
};

impl MetaFrame {
    /// Proposed Features in dependency order, available before Preview or Fit.
    /// Providers precede readers. Admission can still refuse a definition.
    pub fn dependency_order(&self) -> Vec<&str> {
        let features = &self.essence().features;
        self.dependencies()
            .order()
            .into_iter()
            .filter_map(|index| features[index].feature.name())
            .collect()
    }

    /// Project one MetaFrame instance and its three Component records as a
    /// graph. The caller must supply records from the same stage. Component
    /// validation does not verify their shared provenance or folder chain.
    pub fn stage_sources(
        instance: &crate::collections::dataset::core::frame::Instance,
        model: &crate::collections::dataset::core::frame::ConceptFrames,
        features: &crate::collections::dataset::core::frame::ConceptFrames,
        plan: &crate::collections::dataset::core::frame::ConceptFrames,
    ) -> Result<
        crate::collections::dataset::base_frame::graph_source::GraphSources,
        crate::collections::dataset::core::frame::FrameError,
    > {
        use crate::collections::dataframe::lit;
        use crate::collections::dataset::{
            base_frame::graph_source::{GraphSources, LinkSource, NodeSource},
            core::{
                frame::{ConceptDriver, FrameError},
                table::Table,
            },
            feature::FeatureFrames,
            plan::PlanFrames,
        };
        if instance.level != "mf" || !matches!(instance.mode.as_deref(), Some("Fit" | "Preview")) {
            return Err(FrameError::refused(
                "metaframe",
                "expected an mf instance with Fit or Preview mode",
            ));
        }
        let context = PlanFrames::mediation_sources(plan, model, features)?;
        let feature = FeatureFrames::from_frames(features)?;
        let root = Table::new("metaframe")
            .text("id", ["metaframe"])
            .text("label", ["MetaFrame"])
            .opt_text("name", vec![None])
            .opt_text("kind", vec![None])
            .opt_u64("position", vec![None])
            .opt_text("status", vec![None])
            .opt_text("ground", vec![None])
            .opt_text("modality", vec![None])
            .opt_text("subject", vec![None])
            .build()?;
        let nodes = context
            .nodes
            .scan()
            .collect_frame()?
            .vstack(&root)?
            .with_columns(&[
                lit(instance.beginning.clone()).alias("beginning"),
                lit(instance.end.clone()).alias("end"),
                lit(instance.mode.clone().expect("checked")).alias("mode"),
            ])?;
        let mut targets = vec!["model".to_string(), "plan".to_string()];
        let mut kinds = vec!["HAS_MODEL", "HAS_PLAN"];
        for entry in &feature.features {
            targets.push(format!("feature:{}", entry.name));
            kinds.push("HAS_FEATURE");
        }
        let root_links = Table::new("metaframe")
            .text(
                "id",
                (0..targets.len()).map(|i| format!("metaframe:link:{i}")),
            )
            .text("source", std::iter::repeat_n("metaframe", targets.len()))
            .text("kind", kinds)
            .text("target", targets.iter().map(String::as_str))
            .opt_text("force", vec![None; targets.len()])
            .build()?;
        let links = context.links.scan().collect_frame()?.vstack(&root_links)?;
        Ok(GraphSources::new(
            NodeSource::from_lazy(nodes.lazy())?,
            LinkSource::from_lazy(links.lazy())?,
        ))
    }
}

/// A borrowed diagnostic view. Dependency order is derived from definitions;
/// admission order is not an execution trace. No evaluation, optimization,
/// serialization or persistence is performed by formatting this view.
pub struct StageInspection<'a> {
    stage: &'a MetaFrameMaterialization,
}

impl MetaFrameMaterialization {
    pub fn inspect(&self) -> StageInspection<'_> {
        StageInspection { stage: self }
    }

    /// A live stage has the executable Feature definitions. Unlike the saved
    /// DAG (one edge per pair), it can identify each column read from a
    /// provider. Keep the marks and their typing independent of admission.
    pub fn typed_stage_sources(
        &self,
    ) -> Result<
        crate::collections::dataset::base_frame::graph_source::GraphSources,
        crate::collections::dataset::core::frame::FrameError,
    > {
        use crate::collections::dataframe::{
            col, lit,
            pl::{DataType, NULL},
        };
        use crate::collections::dataset::{
            base_frame::graph_source::{GraphSources, LinkSource},
            core::table::Table,
        };
        let graph = self.stage_sources()?;
        let model = self.meta_frame();
        let edges = model.typed_dependencies();
        let marks: std::collections::BTreeMap<_, _> = model
            .dependencies()
            .labels()
            .iter()
            .zip(&model.essence().features)
            .map(|(label, feature)| (label.as_str(), feature.featstruct.as_ref()))
            .collect();
        let sort = |feature: &str, column: &str| {
            model.schema()?.sort_said_of(*marks.get(feature)?, column)
        };
        let dependencies = Table::new("metaframe")
            .text("id", (0..edges.len()).map(|i| format!("dependency:{i}")))
            .text(
                "source",
                edges.iter().map(|e| format!("feature:{}", e.link.feature)),
            )
            .text("kind", edges.iter().map(|_| "DEPENDS_ON"))
            .text(
                "target",
                edges.iter().map(|e| format!("feature:{}", e.link.provider)),
            )
            .opt_text("force", vec![None; edges.len()])
            .text("column", edges.iter().map(|e| e.link.column.clone()))
            .opt_text(
                "requires",
                edges
                    .iter()
                    .map(|e| sort(&e.link.feature, &e.link.column))
                    .collect(),
            )
            .opt_text(
                "provides",
                edges
                    .iter()
                    .map(|e| sort(&e.link.provider, &e.link.column))
                    .collect(),
            )
            .text("typing", edges.iter().map(|e| e.typing.as_str()))
            .build()?;
        let others = graph
            .links
            .scan()
            .filter(col("kind").neq(lit("DEPENDS_ON")));
        let links = others
            .collect_frame()?
            .with_columns(
                &["column", "requires", "provides", "typing"]
                    .map(|field| lit(NULL).cast(DataType::String).alias(field)),
            )?
            .vstack(&dependencies)?;
        Ok(GraphSources::new(
            graph.nodes,
            LinkSource::from_lazy(links.lazy())?,
        ))
    }

    /// Graph view of this materialized stage and its Model, Features and Plan.
    pub fn stage_sources(
        &self,
    ) -> Result<
        crate::collections::dataset::base_frame::graph_source::GraphSources,
        crate::collections::dataset::core::frame::FrameError,
    > {
        use crate::collections::dataset::{
            core::frame::{ConceptDriver, Instance},
            feature::FeatureFrames,
            model::ModelFrames,
            plan::PlanFrames,
        };
        let stage = self
            .history()
            .last()
            .expect("a materialization records its own stage");
        let instance = Instance {
            level: "mf".into(),
            beginning: stage.beginning.clone(),
            end: stage.end.clone(),
            mode: Some(format!("{:?}", self.mode())),
        };
        MetaFrame::stage_sources(
            &instance,
            &ModelFrames::from_materialization(self).frames()?,
            &FeatureFrames::from_materialization(self).frames()?,
            &PlanFrames::of(self.meta_frame().plan()).frames()?,
        )
    }
}

impl StageInspection<'_> {
    /// The stage's BaseFrame realization, including its Node, Link and Path.
    pub fn base(&self) -> &BaseFrame {
        self.stage.base_ref()
    }

    /// The stage's Model–Feature–Plan determination, retained as MetaFrame.
    pub fn meta(&self) -> &MetaFrame {
        self.stage.meta_frame()
    }

    pub fn admission(&self) -> &Admission {
        self.stage.admission()
    }

    /// Providers before readers, derived from the existing dependency analysis.
    /// Includes refused definitions and does not claim to record runtime events.
    pub fn dependency_order(&self) -> Vec<&str> {
        self.meta().dependency_order()
    }
}

impl fmt::Display for StageInspection<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let current = self
            .stage
            .history()
            .last()
            .expect("a materialization records its own stage");
        writeln!(
            f,
            "BaseFrame–MetaFrame (local history index {}, {:?})",
            self.stage.history().len() - 1,
            self.stage.mode()
        )?;
        writeln!(f, "  Beginning: {}", current.beginning)?;
        writeln!(f, "  End:       {}", current.end)?;

        writeln!(f, "{}", self.base().inspect())?;

        writeln!(f, "MetaFrame — determination")?;
        writeln!(f, "  Model: {}", self.meta().essence().spec.id.0)?;
        writeln!(
            f,
            "  Model Form: {}",
            if self.meta().schema().is_some() {
                "present"
            } else {
                "not supplied"
            }
        )?;
        let plan = self.meta().plan();
        writeln!(f, "  Plan: {}", plan.name().unwrap_or("<unnamed>"))?;
        // Describe the authored source only. Variable-bound inputs and Preview
        // slices are not captured as a general input snapshot by this API.
        match plan.source() {
            PlanSource::Base(base) => writeln!(
                f,
                "  Authored source: BaseFrame, {} row(s), with its Path",
                base.row_count()
            )?,
            PlanSource::Value(dataset) => writeln!(
                f,
                "  Authored source: Dataset, {} row(s)",
                dataset.row_count()
            )?,
            PlanSource::Var(name) => writeln!(
                f,
                "  Authored source: Dataset binding `{name}` (resolved input not retained here)"
            )?,
        }
        writeln!(f, "  Authored Plan steps: {}", plan.describe_steps())?;
        writeln!(f, "  Feature decisions (definition order):")?;
        for (position, marked) in self.meta().essence().features.iter().enumerate() {
            let name = marked.feature.name().unwrap_or("<unnamed>");
            write!(
                f,
                "    {position}: {name} ({:?}, {:?}, {} operation(s))",
                marked.subject,
                marked.modality,
                marked.feature.operations().len()
            )?;
            if self.admission().is_admitted(name) {
                writeln!(f, " — admitted")?;
            } else if let Some(refusal) = self
                .admission()
                .refused()
                .iter()
                .find(|r| r.feature == name)
            {
                writeln!(
                    f,
                    " — refused: {}: {}",
                    refusal.reason.as_str(),
                    refusal.ground
                )?;
            } else {
                writeln!(f, " — no admission record")?;
            }
        }
        writeln!(
            f,
            "  Dependency order (derived, includes refused definitions): {:?}",
            self.dependency_order()
        )?;
        writeln!(
            f,
            "  Dependencies (reader, provider): {:?}",
            self.meta().dependencies().dag().edges()
        )?;
        write!(
            f,
            "Recorded decisions and derived dependencies are not a runtime event trace."
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::{col, lit};
    use crate::collections::dataset::{
        feature::Feature,
        model::{ModelId, ModelKind, ModelSpec, ModelView},
        plan::{EvalMode, JudgmentInput, Plan, PlanEnv},
        Dataset,
    };

    fn model(id: &str) -> ModelSpec {
        ModelSpec {
            id: ModelId(id.into()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Tokens,
            output: ModelView::Features,
            description: None,
        }
    }

    #[test]
    fn inspection_keeps_base_and_meta_distinct_and_reports_dependency_order_with_refusals() {
        let source = Dataset::new(crate::tbl_def!((text: ["concept", "judgment"])).unwrap());
        let meta = MetaFrame::build(
            model("inspect"),
            None,
            vec![
                JudgmentInput::contingent(Feature::additive("long", col("chars").gt(lit(7u32)))),
                JudgmentInput::contingent(Feature::additive(
                    "chars",
                    col("text").str().len_chars(),
                )),
                JudgmentInput::contingent(Feature::additive("missing", col("absent"))),
            ],
            Plan::from_dataset(source)
                .named("long-text")
                .select_where("long"),
        )
        .unwrap();
        let proposed_order = meta.dependency_order();
        assert!(proposed_order.contains(&"missing"));
        let stage = meta.materialize(&PlanEnv::new(), EvalMode::Fit).unwrap();
        let end = stage.appearance().table().fingerprint();
        let before = stage.admission().clone();
        let report = stage.inspect();
        assert!(std::ptr::eq(report.base(), stage.base_ref()));
        assert!(std::ptr::eq(report.meta(), stage.meta_frame()));
        let order = report.dependency_order();
        assert_eq!(order, proposed_order);
        assert!(
            order.iter().position(|&n| n == "chars").unwrap()
                < order.iter().position(|&n| n == "long").unwrap()
        );
        assert!(order.contains(&"missing"));
        let text = report.to_string();
        assert!(text.contains(&report.base().inspect().to_string()));
        assert!(text.contains("BaseFrame — realization"));
        assert!(text.contains("MetaFrame — determination"));
        assert!(text.contains("refused: unrealizable"));
        assert_eq!(report.base().row_count(), 1);
        assert_eq!(stage.appearance().table().fingerprint(), end);
        assert_eq!(*report.admission(), before);

        use crate::collections::dataset::{
            base_frame::statement::Statement,
            dsl::functions::graph::{matching, node, outgoing},
        };
        let sources = stage.stage_sources().unwrap();
        sources.collect_graph().unwrap();
        let query = crate::gql_return!(matching(node("frame").with_label("MetaFrame"), [
            outgoing("r", node("feature").with_label("Feature")).with_type("HAS_FEATURE"),
        ]); feature.name as feature, feature.status as status);
        let result = Statement::new(query, sources).run_base(None, None).unwrap();
        let names = result.node().property("feature").unwrap();
        let statuses = result.node().property("status").unwrap();
        let entries: Vec<_> = names
            .str()
            .unwrap()
            .iter()
            .zip(statuses.str().unwrap().iter())
            .collect();
        assert!(entries.contains(&(Some("missing"), Some("unrealizable"))));
        assert!(entries.contains(&(Some("chars"), Some("admitted"))));
        assert_eq!(entries.len(), 3);
    }

    #[test]
    fn inspection_follows_the_current_stage_without_merging_its_history() {
        let source = Dataset::new(crate::tbl_def!((text: ["one"])).unwrap());
        let first = MetaFrame::build(
            model("first"),
            None,
            vec![JudgmentInput::contingent(Feature::additive(
                "chars",
                col("text").str().len_chars(),
            ))],
            Plan::from_dataset(source),
        )
        .unwrap()
        .materialize(&PlanEnv::new(), EvalMode::Fit)
        .unwrap();
        let second = first
            .then(
                model("second"),
                vec![JudgmentInput::contingent(Feature::additive(
                    "next",
                    lit(true),
                ))],
                |plan| plan,
            )
            .unwrap()
            .materialize(&PlanEnv::new(), EvalMode::Fit)
            .unwrap();
        let report = second.inspect();
        assert_eq!(report.meta().essence().spec.id.0, "second");
        assert_eq!(report.dependency_order(), ["next"]);
        assert!(report.to_string().contains("local history index 1, Fit"));
        assert!(second.history_is_continuous());
        assert_eq!(second.history().len(), 2);
    }
}
