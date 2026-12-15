//! Deterministic linking from a GivenForm Program into a FormVM executable.

use super::{
    FormVmOperation, FormVmOperationKind, GivenFormEnvelope, LogicBinding, ProgramExecutionPlan,
    ProgramFeature, ProgramFeatureId, ProgramFeatureKind, ProgramFeatures, ProgramSpec,
    ProgramSpecError, PureFormPrinciple,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FormLinkBindingStatus {
    Linked,
    DeferredCompatibility,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormLinkBinding {
    pub pattern: String,
    pub operation_sequence: u64,
    pub status: FormLinkBindingStatus,
    pub rationale: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormLinkReport {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logic_binding: Option<LogicBinding>,
    pub bindings: Vec<FormLinkBinding>,
    pub deferred_patterns: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkedExecutableForm {
    pub form_id: String,
    pub principle: PureFormPrinciple,
    pub plan: ProgramExecutionPlan,
    pub features: ProgramFeatures,
    pub given_forms: Vec<GivenFormEnvelope>,
    pub operations: Vec<FormVmOperation>,
    pub link_report: FormLinkReport,
}

#[derive(Debug, Clone, Default)]
pub struct FormLinker;

impl FormLinker {
    pub fn new() -> Self {
        Self
    }

    pub fn link(
        &self,
        program: &ProgramSpec,
        appearance: Option<String>,
    ) -> Result<LinkedExecutableForm, ProgramSpecError> {
        let principle = program.form.as_principle();
        let features = program.define_features()?;
        let plan = ProgramExecutionPlan::new(features.selected_forms.clone(), features.opcodes());
        let given_forms = program.given_forms(appearance)?;
        let mut operations = Vec::new();
        let mut report = FormLinkReport {
            logic_binding: features.logic_binding.clone(),
            ..Default::default()
        };

        push_operation(
            &mut operations,
            None,
            FormVmOperationKind::EstablishPrinciple,
        );

        for feature in features
            .features
            .iter()
            .filter(|f| f.kind == ProgramFeatureKind::ApplicationForm)
        {
            push_operation(
                &mut operations,
                Some(feature),
                FormVmOperationKind::ProjectApplication {
                    application_form: feature.value.clone(),
                },
            );
        }

        let mut lowered_patterns = features
            .operators()
            .map(|feature| {
                let application = feature.id.as_ref().and_then(ProgramFeatureId::application);
                let lowered = lower_pattern(program, &feature.value, application);
                (Some(feature), lowered)
            })
            .collect::<Vec<_>>();
        lowered_patterns.extend(implied_triad(&lowered_patterns));
        lowered_patterns.sort_by_key(|(_, (kind, _, _))| operation_phase(kind));

        for (source, (kind, status, rationale)) in lowered_patterns {
            let derives_task_execution = matches!(kind, FormVmOperationKind::ConstituteTask { .. });
            let pattern = source
                .map(|feature| feature.value.clone())
                .unwrap_or_else(|| implied_pattern_name(&kind));
            let sequence = push_operation(&mut operations, source, kind);
            if status == FormLinkBindingStatus::DeferredCompatibility {
                report.deferred_patterns.push(pattern.clone());
            }
            report.bindings.push(FormLinkBinding {
                pattern,
                operation_sequence: sequence,
                status,
                rationale,
            });
            if derives_task_execution {
                push_operation(
                    &mut operations,
                    None,
                    FormVmOperationKind::ExecuteTask {
                        runtime: "task-daemon".to_string(),
                    },
                );
            }
        }

        let form_id = linked_form_id(&features, &operations);
        Ok(LinkedExecutableForm {
            form_id,
            principle,
            plan,
            features,
            given_forms,
            operations,
            link_report: report,
        })
    }
}

type LoweredPattern<'a> = (
    Option<&'a ProgramFeature>,
    (FormVmOperationKind, FormLinkBindingStatus, String),
);

/// GraphFrame determination and TaskFrame constitution for a Form that names
/// graph operators without declaring them. Form is the Root Frame of both, so
/// its graph work always runs through them; linking says so explicitly.
fn implied_triad<'a>(lowered: &[LoweredPattern<'a>]) -> Vec<LoweredPattern<'a>> {
    let declares = |phase: u8| {
        lowered
            .iter()
            .any(|(_, (kind, _, _))| operation_phase(kind) == phase)
    };
    let names_graph_work = lowered.iter().any(|(_, (kind, _, _))| {
        matches!(
            kind,
            FormVmOperationKind::InvokeOperator { service, operator }
                if super::is_runnable_operator(service, operator)
        )
    });
    if !names_graph_work {
        return Vec::new();
    }

    let rationale =
        "Implied: the Form names graph operators, which run through GraphFrame and TaskFrame";
    let mut implied = Vec::new();
    if !declares(1) {
        implied.push((
            None,
            (
                FormVmOperationKind::DetermineGraph {
                    binding: "graphframe.execution-intent".to_string(),
                },
                FormLinkBindingStatus::Linked,
                rationale.to_string(),
            ),
        ));
    }
    if !declares(2) {
        implied.push((
            None,
            (
                FormVmOperationKind::ConstituteTask {
                    binding: "taskframe.workflow-constitution".to_string(),
                },
                FormLinkBindingStatus::Linked,
                rationale.to_string(),
            ),
        ));
    }
    implied
}

fn implied_pattern_name(kind: &FormVmOperationKind) -> String {
    match kind {
        FormVmOperationKind::DetermineGraph { .. } => "graphframe.determine".to_string(),
        FormVmOperationKind::ConstituteTask { .. } => "taskframe.constitute".to_string(),
        _ => "implied".to_string(),
    }
}

fn operation_phase(kind: &FormVmOperationKind) -> u8 {
    match kind {
        FormVmOperationKind::EstablishPrinciple
        | FormVmOperationKind::ProjectApplication { .. }
        | FormVmOperationKind::DeferredCompatibility { .. } => 0,
        FormVmOperationKind::DetermineGraph { .. } => 1,
        FormVmOperationKind::ConstituteTask { .. } => 2,
        FormVmOperationKind::ExecuteTask { .. } => 3,
        FormVmOperationKind::InvokeOperator { .. } => 4,
        FormVmOperationKind::CollectEvidence { .. } => 5,
        FormVmOperationKind::ReturnForm { .. } => 6,
    }
}

fn push_operation(
    operations: &mut Vec<FormVmOperation>,
    source: Option<&ProgramFeature>,
    kind: FormVmOperationKind,
) -> u64 {
    let sequence = operations.len() as u64;
    let source_pattern = source
        .filter(|feature| feature.kind.is_operator_pattern())
        .map(|feature| feature.value.clone());
    let source_feature = source.and_then(|feature| feature.id.clone());
    let source_application = source_feature
        .as_ref()
        .and_then(ProgramFeatureId::application)
        .map(str::to_owned);
    operations.push(FormVmOperation {
        sequence,
        source_pattern,
        source_application,
        source_feature,
        kind,
    });
    sequence
}

fn lower_pattern(
    program: &ProgramSpec,
    pattern: &str,
    source_application: Option<&str>,
) -> (FormVmOperationKind, FormLinkBindingStatus, String) {
    let binding = |key: &str, fallback: &str| {
        source_application
            .and_then(|name| {
                program
                    .application_forms
                    .iter()
                    .find(|form| form.name == name)
            })
            .and_then(|form| form.specifications.get(key))
            .cloned()
            .unwrap_or_else(|| fallback.to_string())
    };

    match pattern {
        "graphframe.determine" => (
            FormVmOperationKind::DetermineGraph {
                binding: binding("graphframe", "graphframe.execution-intent"),
            },
            FormLinkBindingStatus::Linked,
            "GraphFrame determines a GraphExecutionIntent at run time".to_string(),
        ),
        "taskframe.constitute" => (
            FormVmOperationKind::ConstituteTask {
                binding: binding("taskframe", "taskframe.workflow-constitution"),
            },
            FormLinkBindingStatus::Linked,
            "TaskFrame constitutes determined graph intent as monitored work".to_string(),
        ),
        "dataset.evidence" => (
            FormVmOperationKind::CollectEvidence {
                binding: binding("dataset", "dataset.evidence-return"),
            },
            FormLinkBindingStatus::Linked,
            "Dataset evidence mediates empirical execution back into Form".to_string(),
        ),
        "form.return" => (
            FormVmOperationKind::ReturnForm {
                binding: binding("return", "eval-form.organic-unity"),
            },
            FormLinkBindingStatus::Linked,
            "Form return closes the executable lifecycle".to_string(),
        ),
        _ if is_operator_pattern(pattern) => (
            FormVmOperationKind::InvokeOperator {
                service: operator_service(pattern).to_string(),
                operator: pattern.to_string(),
            },
            FormLinkBindingStatus::Linked,
            "ProgramFeature is bound to an executable operator service".to_string(),
        ),
        _ => (
            FormVmOperationKind::DeferredCompatibility {
                pattern: pattern.to_string(),
            },
            FormLinkBindingStatus::DeferredCompatibility,
            "Pattern is preserved explicitly for the compatibility evaluator".to_string(),
        ),
    }
}

fn is_operator_pattern(pattern: &str) -> bool {
    !pattern.contains('.')
        || [
            "algo.",
            "algorithm.",
            "applications.algorithms.",
            "shell.",
            "procedure.",
            "task.",
            "collections.",
            "dataframe.",
        ]
        .iter()
        .any(|prefix| pattern.starts_with(prefix))
}

fn operator_service(pattern: &str) -> &'static str {
    if pattern.starts_with("shell.")
        || pattern.starts_with("procedure.")
        || pattern.starts_with("task.")
    {
        "form.shell"
    } else if pattern.starts_with("collections.") || pattern.starts_with("dataframe.") {
        "form.datasets"
    } else {
        "form.algorithms"
    }
}

fn linked_form_id(features: &ProgramFeatures, operations: &[FormVmOperation]) -> String {
    let mut hash = 0xcbf29ce484222325_u64;
    // Preserve the existing hash input for Forms without a logic selector.
    let logic = features.logic_binding.iter().flat_map(|binding| {
        [
            "form.logic",
            binding.name.as_str(),
            binding.version.as_deref().unwrap_or_default(),
        ]
    });
    for value in std::iter::once(features.program_name.as_str())
        .chain(logic)
        .chain(
            operations
                .iter()
                .filter_map(|operation| operation.source_pattern.as_deref()),
        )
    {
        for byte in value.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        hash ^= 0xff;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("linked-form-{hash:016x}")
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::form::{ApplicationForm, Context, FormShape, Morph, Shape, Specification};

    fn organon_program() -> ProgramSpec {
        ProgramSpec::new(
            FormShape::new(
                Shape::default(),
                Context::default(),
                Morph::new(vec!["base.normalize".to_string()]),
            ),
            Specification::new("form.organon".to_string(), None, HashMap::new()),
            vec![],
            vec![ApplicationForm::organon()],
            vec!["organon".to_string()],
        )
    }

    #[test]
    fn links_organon_architecture_as_typed_operations() {
        let linked = FormLinker::new().link(&organon_program(), None).unwrap();
        let kinds = linked
            .operations
            .iter()
            .map(|operation| &operation.kind)
            .collect::<Vec<_>>();

        assert!(kinds.iter().any(|kind| matches!(
            kind,
            FormVmOperationKind::DetermineGraph { binding }
                if binding == "graphframe.execution-intent"
        )));
        assert!(kinds.iter().any(|kind| matches!(
            kind,
            FormVmOperationKind::ConstituteTask { binding }
                if binding == "taskframe.workflow-constitution"
        )));
        assert!(kinds
            .iter()
            .any(|kind| matches!(kind, FormVmOperationKind::CollectEvidence { .. })));
        assert!(kinds
            .iter()
            .any(|kind| matches!(kind, FormVmOperationKind::ReturnForm { .. })));
        assert!(kinds
            .iter()
            .any(|kind| matches!(kind, FormVmOperationKind::ExecuteTask { .. })));
        assert_eq!(linked.link_report.deferred_patterns, vec!["base.normalize"]);
        let determine = linked
            .operations
            .iter()
            .position(|operation| {
                matches!(operation.kind, FormVmOperationKind::DetermineGraph { .. })
            })
            .unwrap();
        let constitute = linked
            .operations
            .iter()
            .position(|operation| {
                matches!(operation.kind, FormVmOperationKind::ConstituteTask { .. })
            })
            .unwrap();
        let evidence = linked
            .operations
            .iter()
            .position(|operation| {
                matches!(operation.kind, FormVmOperationKind::CollectEvidence { .. })
            })
            .unwrap();
        assert!(determine < constitute && constitute < evidence);
    }

    #[test]
    fn a_base_pattern_and_an_application_pattern_keep_their_own_origins() {
        let mut program = organon_program();
        program.form.morph = Morph::new(vec!["algo.pagerank".into()]);
        program.application_forms[0].patterns = vec!["algo.pagerank".into()];
        let linked = FormLinker::new().link(&program, None).unwrap();
        let origins = linked
            .operations
            .iter()
            .filter(|op| op.source_pattern.as_deref() == Some("algo.pagerank"))
            .map(|op| op.source_application.as_deref())
            .collect::<Vec<_>>();
        assert_eq!(origins, [None, Some("organon")]);
        let operations = serde_json::to_value(&linked.operations).unwrap();
        let addresses: Vec<_> = operations
            .as_array()
            .unwrap()
            .iter()
            .filter(|op| op["sourcePattern"] == "algo.pagerank")
            .map(|op| op["sourceFeature"].clone())
            .collect();
        assert_eq!(
            addresses,
            [
                serde_json::json!({"origin": "base_pattern", "index": 0}),
                serde_json::json!({"origin": "application_pattern", "name": "organon", "index": 0}),
            ]
        );
    }

    #[test]
    fn each_return_uses_its_own_binding_after_selection_and_phase_sorting() {
        let mut program = organon_program();
        program.form.morph = Morph::new(vec!["form.return".into()]);
        let app = |name: &str| {
            ApplicationForm::new(
                name.into(),
                "test".into(),
                vec![],
                vec![
                    "form.return".into(),
                    "algo.pagerank".into(),
                    "form.return".into(),
                ],
                HashMap::from([("return".into(), format!("return.{name}"))]),
            )
        };
        program.application_forms = vec![app("a"), app("unused"), app("b")];
        program.selected_forms = vec!["b".into(), "a".into()];
        let linked = FormLinker::new().link(&program, None).unwrap();

        let returns = linked
            .operations
            .iter()
            .filter_map(|op| {
                let FormVmOperationKind::ReturnForm { binding } = &op.kind else {
                    return None;
                };
                Some((binding.as_str(), op.source_feature.clone().unwrap()))
            })
            .collect::<Vec<_>>();
        let origin = |name: &str, index| ProgramFeatureId::ApplicationPattern {
            name: name.into(),
            index,
        };
        assert_eq!(
            returns,
            [
                (
                    "eval-form.organic-unity",
                    ProgramFeatureId::BasePattern { index: 0 }
                ),
                ("return.b", origin("b", 0)),
                ("return.b", origin("b", 2)),
                ("return.a", origin("a", 0)),
                ("return.a", origin("a", 2)),
            ]
        );
        for op in &linked.operations {
            if let Some(id) = &op.source_feature {
                let declaration = linked.features.by_id(id).unwrap();
                assert_eq!(op.source_application.as_deref(), id.application());
                if let Some(pattern) = &op.source_pattern {
                    assert_eq!(pattern, &declaration.value);
                }
            } else {
                assert!(op.source_pattern.is_none() && op.source_application.is_none());
            }
        }
    }

    #[test]
    fn old_operations_remain_readable_without_inventing_declarations() {
        let old = serde_json::json!({
            "sequence": 0, "sourcePattern": "algo.pagerank", "sourceApplication": null,
            "kind": {"invoke_operator":{"service":"form.algorithms","operator":"algo.pagerank"}}
        });
        let operation: FormVmOperation = serde_json::from_value(old.clone()).unwrap();
        assert_eq!(operation.source_feature, None);
        assert_eq!(serde_json::to_value(operation).unwrap(), old);
    }

    #[test]
    fn linked_identity_is_deterministic() {
        let linker = FormLinker::new();
        let first = linker.link(&organon_program(), None).unwrap();
        let second = linker.link(&organon_program(), None).unwrap();
        assert_eq!(first.form_id, second.form_id);
    }
}
