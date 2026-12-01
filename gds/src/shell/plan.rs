//! Shell plans: ordered calls awaiting a graph.
//!
//! A call names a Component, a mode and a JSON configuration. Building a plan
//! checks that every Component exists and supports its mode; the configuration
//! is checked by the evaluator before any call runs.

use serde_json::{Map, Value};

use super::component::{ShellComponent, ShellComponentKind};
use crate::projection::eval::algorithm::ExecutionMode;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ShellPlanError {
    #[error("unknown Shell Component `{0}`")]
    UnknownComponent(String),

    #[error("Shell Component `{component}` does not support mode `{}`", mode.as_str())]
    UnsupportedMode {
        component: &'static str,
        mode: ExecutionMode,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct ShellCall {
    component: ShellComponent,
    mode: ExecutionMode,
    config: Map<String, Value>,
}

impl ShellCall {
    pub fn new(component: &str, mode: ExecutionMode) -> Result<Self, ShellPlanError> {
        let component = ShellComponent::named(component)
            .ok_or_else(|| ShellPlanError::UnknownComponent(component.to_string()))?;
        if !component.supports(mode) {
            return Err(ShellPlanError::UnsupportedMode {
                component: component.name(),
                mode,
            });
        }
        Ok(Self {
            component,
            mode,
            config: Map::new(),
        })
    }

    pub fn with(mut self, key: impl Into<String>, value: impl Into<Value>) -> Self {
        self.config.insert(key.into(), value.into());
        self
    }

    pub fn component(&self) -> ShellComponent {
        self.component
    }

    pub fn mode(&self) -> ExecutionMode {
        self.mode
    }

    pub fn config(&self) -> &Map<String, Value> {
        &self.config
    }
}

/// Ordered Shell calls. Each call runs on the graph left by the call before.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShellPlan {
    calls: Vec<ShellCall>,
}

impl ShellPlan {
    pub fn new() -> Self {
        Self::default()
    }

    /// Begin a call; finish it to return the extended plan.
    pub fn call(
        self,
        component: &str,
        mode: ExecutionMode,
    ) -> Result<ShellCallBuilder, ShellPlanError> {
        Ok(ShellCallBuilder {
            plan: self,
            call: ShellCall::new(component, mode)?,
        })
    }

    pub fn push(mut self, call: ShellCall) -> Self {
        self.calls.push(call);
        self
    }

    pub fn calls(&self) -> &[ShellCall] {
        &self.calls
    }

    pub fn len(&self) -> usize {
        self.calls.len()
    }

    pub fn is_empty(&self) -> bool {
        self.calls.is_empty()
    }

    pub fn has_kind(&self, kind: ShellComponentKind) -> bool {
        self.calls.iter().any(|call| call.component.kind() == kind)
    }

    /// Whether any call leaves a changed graph behind.
    pub fn mutates(&self) -> bool {
        self.calls
            .iter()
            .any(|call| call.mode.is_in_memory_mutation())
    }
}

#[derive(Debug, Clone)]
pub struct ShellCallBuilder {
    plan: ShellPlan,
    call: ShellCall,
}

impl ShellCallBuilder {
    pub fn with(mut self, key: impl Into<String>, value: impl Into<Value>) -> Self {
        self.call = self.call.with(key, value);
        self
    }

    pub fn finish(self) -> ShellPlan {
        self.plan.push(self.call)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plan_names_only_components_in_modes_they_declare() {
        assert_eq!(
            ShellPlan::new()
                .call("no_such_component", ExecutionMode::Stream)
                .unwrap_err(),
            ShellPlanError::UnknownComponent("no_such_component".to_string())
        );
        assert_eq!(
            ShellPlan::new()
                .call("pagerank", ExecutionMode::Train)
                .unwrap_err(),
            ShellPlanError::UnsupportedMode {
                component: "pagerank",
                mode: ExecutionMode::Train,
            }
        );

        let plan = ShellPlan::new()
            .call("pagerank", ExecutionMode::MutateNodeProperty)
            .unwrap()
            .with("mutateProperty", "rank")
            .finish()
            .call("node_classification.train", ExecutionMode::Train)
            .unwrap()
            .with("pipeline", "recipe")
            .finish();

        assert_eq!(plan.len(), 2);
        assert!(plan.mutates());
        assert!(plan.has_kind(ShellComponentKind::Algorithm));
        assert!(plan.has_kind(ShellComponentKind::Pipeline));
        assert_eq!(plan.calls()[0].config()["mutateProperty"], "rank");
    }

    #[test]
    fn components_take_their_modes_from_the_specs() {
        let pagerank = ShellComponent::named("pagerank").unwrap();
        assert_eq!(pagerank.kind(), ShellComponentKind::Algorithm);
        assert_eq!(
            pagerank.modes(),
            &[
                ExecutionMode::Stream,
                ExecutionMode::Stats,
                ExecutionMode::MutateNodeProperty
            ]
        );
        let all = ShellComponent::all();
        assert!(all.iter().any(|component| component.name() == "wcc"));
        assert!(all
            .iter()
            .any(|component| component.name() == "node_classification.predict"));
    }
}
