//! Host-bound Frame operations. A Shell call carries a name. The typed inputs
//! stay with the compiled intent and each Task owns its returned objects.
use crate::collections::dataset::{
    base_frame::{gql_ir::AstNode, source_provider::SourceArguments, statement::Statement},
    core::{DatasetOrb, FrameObject},
    corpus::Corpus,
    language::Language,
    logic_frame::LogicFrame,
    meta_frame::MetaFrame,
    oculus::OculusHandle,
    plan::{EvalMode, PlanEnv, PlanSource},
};
use serde_json::{json, Value};
use std::sync::Arc;

/// An operation over a native Object. Its binding name is also its output
/// artifact ID. A Plan variable missing from PlanEnv names a BaseFrame input.
#[derive(Clone)]
pub enum FrameAnalysis {
    Gql {
        statement: Statement,
        args: Option<SourceArguments>,
    },
    Sml {
        frame: Arc<MetaFrame>,
        env: PlanEnv,
        mode: EvalMode,
    },
    /// The HOL automation step currently checks a stage and admits Language modules.
    Hol {
        stage: String,
        corpus: Arc<Corpus>,
        language: Language,
    },
    Inspect {
        logic: String,
        query: AstNode,
        args: Option<SourceArguments>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Level {
    BaseFrame,
    MetaFrame,
    LogicFrame,
}

impl Level {
    pub(super) fn of(frame: &FrameObject) -> Self {
        match frame {
            FrameObject::Base(_) => Self::BaseFrame,
            FrameObject::Meta(_) => Self::MetaFrame,
            FrameObject::Logic(_) => Self::LogicFrame,
        }
    }
}

impl FrameAnalysis {
    pub fn component(&self) -> &'static str {
        match self {
            Self::Gql { .. } => "analytics.gql",
            Self::Sml { .. } => "analytics.sml",
            Self::Hol { .. } => "analytics.hol",
            Self::Inspect { .. } => "analytics.inspect",
        }
    }

    pub(super) fn output(&self) -> Level {
        match self {
            Self::Gql { .. } | Self::Inspect { .. } => Level::BaseFrame,
            Self::Sml { .. } => Level::MetaFrame,
            Self::Hol { .. } => Level::LogicFrame,
        }
    }

    pub(super) fn input(&self) -> Option<(&str, Level)> {
        match self {
            Self::Gql { .. } => None,
            Self::Sml { frame, env, .. } => match frame.plan().source() {
                PlanSource::Var(id) if env.get_dataset(id).is_none() => {
                    Some((id, Level::BaseFrame))
                }
                _ => None,
            },
            Self::Hol { stage, .. } => Some((stage, Level::MetaFrame)),
            Self::Inspect { logic, .. } => Some((logic, Level::LogicFrame)),
        }
    }

    pub(super) fn run(&self, id: &str, world: &mut DatasetOrb) -> Result<Value, String> {
        let eye = OculusHandle::new();
        let input = self
            .input()
            .map(|(name, expected)| {
                world
                    .artifact(name)
                    .and_then(|a| a.frame())
                    .filter(|f| Level::of(f) == expected)
                    .ok_or_else(|| format!("expected {expected:?} artifact {name:?}"))
            })
            .transpose()?;
        let (object, facts) = match self {
            Self::Gql { statement, args } => {
                let base = eye
                    .gql(statement, args.as_ref(), None)
                    .map_err(|e| e.to_string())?;
                (FrameObject::Base(Arc::new(base)), json!({}))
            }
            Self::Sml { frame, env, mode } => {
                let mut env = env.clone();
                if let (PlanSource::Var(name), Some(FrameObject::Base(base))) =
                    (frame.plan().source(), input)
                {
                    env = env.bind_base(name, base.as_ref().clone());
                }
                let stage = eye.sml(frame, &env, *mode).map_err(|e| e.to_string())?;
                let facts = json!({
                    "mode": format!("{mode:?}"),
                    "admitted": stage.admission().admitted().len(),
                    "refused": stage.admission().refused().len(),
                });
                (FrameObject::Meta(Arc::new(stage)), facts)
            }
            Self::Hol {
                corpus, language, ..
            } => {
                let Some(FrameObject::Meta(stage)) = input else {
                    return Err("missing MetaFrame".into());
                };
                let logic = LogicFrame::from_materialization(
                    corpus.as_ref().clone(),
                    stage.as_ref().clone(),
                    language.clone(),
                )
                .map_err(|e| e.to_string())?;
                let facts = json!({
                    "admitted": logic.logic().modules().len(),
                    "refused": logic.refused_modules().len(),
                });
                (FrameObject::Logic(Arc::new(logic)), facts)
            }
            Self::Inspect { query, args, .. } => {
                let Some(FrameObject::Logic(logic)) = input else {
                    return Err("missing LogicFrame".into());
                };
                let sources = logic.stage_sources().map_err(|e| e.to_string())?;
                let statement = Statement::new(query.clone(), sources);
                let base = eye
                    .gql(&statement, args.as_ref(), None)
                    .map_err(|e| e.to_string())?;
                (FrameObject::Base(Arc::new(base)), json!({}))
            }
        };
        let rows = object.table().row_count();
        world.insert_frame(id, object).map_err(|e| e.to_string())?;
        Ok(json!({
            "analysis": id,
            "input": self.input().map(|(name, _)| name),
            "artifactIds": [id],
            "frame": format!("{:?}", self.output()),
            "rowCount": rows,
            "facts": facts,
        }))
    }
}
