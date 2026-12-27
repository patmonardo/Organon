//! Form Server tests: evaluation, runs through the triad, judgment.

use super::*;
use crate::form::{FormRequest, FormServer};

use std::collections::HashMap;
use std::sync::Arc;

use serde_json::json;

use crate::form::{
    ApplicationForm, Context, FormShape, Morph, ProgramSpec, PureFormOp, PureFormVmPhase, Shape,
    Specification,
};
use crate::types::catalog::GraphCatalog;
use crate::types::catalog::InMemoryGraphCatalog;
use crate::types::graph_store::DefaultGraphStore;
use crate::types::random::RandomGraphConfig;

struct TestEvidenceProvider;

impl crate::form::FormEvidenceProvider for TestEvidenceProvider {
    fn collect(
        &self,
        request: &crate::form::FormEvidenceCollectionRequest,
    ) -> Result<Vec<crate::form::FormVmEvidenceRef>, String> {
        let job_id = request
            .task_job_id
            .as_deref()
            .ok_or_else(|| "test evidence requires a task job".to_string())?;
        Ok(vec![crate::form::FormVmEvidenceRef::new(
            "dataset_artifact",
            format!("dataset://form-runs/{}/{job_id}", request.run_id.as_str()),
        )])
    }
}

fn sample_program() -> ProgramSpec {
    ProgramSpec {
        form: FormShape::new(
            Shape::default(),
            Context::new(vec![], vec![], "kernel".to_string(), vec![]),
            Morph::new(vec!["base.normalize".to_string()]),
        ),
        gdsl: Specification {
            name: "gdsl.core".to_string(),
            version: Some("0.1.0".to_string()),
            attributes: HashMap::new(),
        },
        sdsl: vec![],
        application_forms: vec![ApplicationForm {
            name: "centrality".to_string(),
            domain: "graph-ml".to_string(),
            features: vec!["feature.centrality".to_string()],
            patterns: vec!["algo.pagerank".to_string()],
            specifications: HashMap::new(),
        }],
        selected_forms: vec!["centrality".to_string()],
    }
}

#[test]
fn mvc_is_selected_by_the_form_and_survives_a_contract_round_trip() {
    let server = FormServer::new();
    let mut program = sample_program();
    program.sdsl = vec![Specification::new(
        "MVC".into(),
        Some("1".into()),
        HashMap::from([("model".into(), "Contact".into())]),
    )];
    let plain = server.evaluate(program.clone()).unwrap();
    assert!(plain.link_report.logic_binding.is_none());
    let legacy = serde_json::to_value(&plain.link_report).unwrap();
    assert!(legacy.get("logicBinding").is_none());
    assert_eq!(
        serde_json::from_value::<FormLinkReport>(legacy).unwrap(),
        plain.link_report
    );

    let program = program.with_logic("MVC");
    let bound = server.evaluate(program.clone()).unwrap();
    let target = bound.link_report.logic_binding.as_ref().unwrap();
    let features = &bound.executable.features;
    assert_eq!(features.logic_binding.as_ref(), Some(target));
    assert_eq!(features.by_id(&target.source_feature).unwrap().value, "MVC");
    assert_eq!(
        program.specification_binding(&target.source_feature),
        Some(&program.sdsl[0])
    );
    assert_eq!(bound.vm_operations, plain.vm_operations);
    assert_ne!(bound.linked_form_id, plain.linked_form_id);
    let contract: FormContract =
        serde_json::from_value(serde_json::to_value(bound.contract).unwrap()).unwrap();
    let replay = server.evaluate(contract.into_program_spec()).unwrap();
    assert_eq!(replay.executable, bound.executable);
}

#[test]
fn logic_requires_one_matching_sdsl_before_execution() {
    let mut program = sample_program();
    program.gdsl.name = "MVC".into();
    program.application_forms[0].domain = "MVC".into();
    let reject = |program: ProgramSpec, expected: ProgramSpecError| {
        assert_eq!(program.compile_execution_plan().unwrap_err(), expected);
        assert_eq!(program.compile().unwrap_err(), expected);
        assert_eq!(
            FormLinker::new().link(&program, None).unwrap_err(),
            expected
        );
    };
    reject(
        program.clone().with_logic(" "),
        ProgramSpecError::EmptyLogicTarget,
    );
    reject(
        program.clone().with_logic("MVC"),
        ProgramSpecError::UnknownLogicTarget("MVC".into()),
    );
    for version in ["1", "2"] {
        program.sdsl.push(Specification::new(
            "MVC".into(),
            Some(version.into()),
            HashMap::new(),
        ));
    }
    assert!(program.logic_binding().unwrap().is_none());
    reject(
        program.with_logic("MVC"),
        ProgramSpecError::AmbiguousLogicTarget("MVC".into()),
    );
}

#[test]
fn evaluator_preserves_organon_application_form_identity() {
    let program = ProgramSpec {
        form: FormShape::new(
            Shape::default(),
            Context::new(vec![], vec![], "kernel".to_string(), vec![]),
            Morph::new(vec!["base.normalize".to_string()]),
        ),
        gdsl: Specification::new("form.organon".to_string(), None, HashMap::new()),
        sdsl: vec![],
        application_forms: vec![ApplicationForm::organon()],
        selected_forms: vec!["organon".to_string()],
    };

    let result = FormEvaluator::new()
        .evaluate(FormEvalRequest::new(program))
        .expect("Organon Form evaluation should succeed");

    assert_eq!(result.plan.selected_forms, vec!["organon"]);
    assert_eq!(result.contract.selected_forms, vec!["organon"]);
    assert_eq!(
        result.plan.patterns,
        vec![
            "base.normalize",
            "graphframe.determine",
            "taskframe.constitute",
            "dataset.evidence",
            "form.return",
        ]
    );
    assert_eq!(result.pre_eval.given_forms.len(), 1);
    assert_eq!(result.pre_eval.given_forms[0].application_form, "organon");
    assert_eq!(
        result.pre_eval.given_forms[0].monadic_evaluation,
        MonadicEvaluationState::Pending
    );
    assert_eq!(
        result.vm_trace.entries.first().map(|entry| entry.phase),
        Some(PureFormVmPhase::Loaded)
    );
    assert!(result.vm_trace.entries.iter().any(|entry| {
        entry.operation == PureFormOp::ProjectApplicationForm("organon".to_string())
    }));
    assert_eq!(
        result.vm_trace.entries.last().map(|entry| entry.phase),
        Some(PureFormVmPhase::ReturnedToEval)
    );
}

#[test]
fn evaluates_program_into_plan_and_contract() {
    let evaluator = FormEvaluator::new();
    let result = evaluator
        .evaluate(FormEvalRequest::new(sample_program()))
        .expect("evaluation should succeed");

    assert_eq!(
        result.plan.patterns,
        vec!["base.normalize", "algo.pagerank"]
    );
    assert_eq!(result.contract.selected_forms, vec!["centrality"]);
    assert_eq!(result.pre_eval.given_forms.len(), 1);
    assert_eq!(
        result.pre_eval.given_forms[0].effect_entity,
        "entity::centrality"
    );
    assert_eq!(
        result.pre_eval.given_forms[0].monadic_evaluation,
        MonadicEvaluationState::Pending
    );
}

#[test]
fn formdb_binds_each_selected_application_before_evaluation() {
    let mut program = sample_program();
    let app = &mut program.application_forms[0];
    app.specifications = HashMap::from([
        ("principle.shape".into(), "network".into()),
        ("principle.context".into(), "referrals".into()),
        ("principle.morph".into(), "rank".into()),
        ("effect.entity".into(), "contact".into()),
        ("effect.property".into(), "score".into()),
        ("effect.aspect".into(), "influence".into()),
    ]);
    let mut second = app.clone();
    second.name = "review".into();
    second
        .specifications
        .insert("effect.aspect".into(), "reviewed".into());
    program.application_forms.push(second);
    program.selected_forms.insert(0, "review".into());

    let result = FormEvaluator::new()
        .evaluate_with_appearance(FormEvalRequest::new(program.clone()), Some("orders".into()))
        .unwrap();
    let rows = result.pre_eval.given_forms;
    assert_eq!(rows[0].application_form, "review");
    assert_eq!(rows[0].effect_aspect, "reviewed");
    assert_eq!(rows[1].principle_shape, "network");
    assert_eq!(rows[1].principle_context, "referrals");
    assert_eq!(rows[1].principle_morph, "rank");
    assert_eq!(rows[1].effect_entity, "contact");
    assert_eq!(rows[1].effect_property, "score");
    assert_eq!(rows[1].effect_aspect, "influence");
    assert_eq!(rows[1].monadic_evaluation, MonadicEvaluationState::Pending);

    program.application_forms[0]
        .specifications
        .remove("effect.aspect");
    assert!(matches!(
        program.given_forms(None),
        Err(ProgramSpecError::InvalidPillar(_, "effect.aspect"))
    ));
}

#[test]
fn round_trips_contract_to_program_spec() {
    let program = sample_program();
    let contract = FormContract::from_program_spec(&program);
    let rebuilt = contract.into_program_spec();

    assert_eq!(program, rebuilt);
}

#[test]
fn app_frame_binds_one_graph_snapshot_and_runs_the_inspected_task() {
    let server = FormServer::new();
    let catalog: Arc<dyn GraphCatalog> = Arc::new(InMemoryGraphCatalog::new());
    let store = Arc::new(DefaultGraphStore::random(&RandomGraphConfig::seeded(84)).unwrap());
    catalog.set("world", Arc::clone(&store));
    let mut program = sample_program().with_logic("MVC");
    program
        .sdsl
        .push(Specification::new("MVC".into(), None, HashMap::new()));
    let mut request = FormRequest::new(program, "astra");
    request.default_input = json!({"graphName": "world", "outputGraphName": "result"});

    let prepared: PreparedForm<'_> = server.prepare(request, Arc::clone(&catalog)).unwrap();
    let frame: &AppFrame = prepared.app_frame();
    assert_eq!(frame.graph_name(), Some("world"));
    let lifecycle = &prepared.evaluation().vm_lifecycle;
    assert_eq!(lifecycle.state, FormVmLifecycleState::ReadyForEvaluation);
    let run_id = FormRunId::new(&lifecycle.run_id);
    let binding = prepared.logic_binding().unwrap().clone();
    assert_eq!(binding.name, "MVC");
    let intent = frame.graph_intent().unwrap();
    assert!(std::ptr::eq(intent, frame.task_frame().unwrap().program()));
    assert!(Arc::ptr_eq(intent.store(), &store));
    assert_eq!(intent.persist_as(), Some("result"));
    assert!(server.inspect_run(&run_id).is_none());
    assert!(server.task_daemon().jobs().is_empty());
    assert!(catalog.get("result").is_none());

    // The name can disappear between inspection and execution. No second
    // catalog lookup or fresh evaluation should be needed.
    GraphCatalog::drop(catalog.as_ref(), &["world"], true).unwrap();
    let print = prepared.run().unwrap();
    assert!(print.ok);
    assert_eq!(print.run_report.run_id, run_id);
    assert_eq!(print.linked_form.link_report.logic_binding, Some(binding));
    assert_eq!(server.inspect_run_report(&run_id), Some(print.run_report));
    let job = print.task_job_receipt.unwrap();
    assert_eq!(job.owner, "astra");
    assert_eq!(job.calls.len(), 1);
    assert_eq!(server.task_daemon().jobs().len(), 1);
    assert_eq!(job.persisted_graph.as_deref(), Some("result"));
    assert!(catalog.get("result").is_some());
}

#[test]
fn dropping_one_prepared_form_releases_only_its_own_work() {
    let server = FormServer::new();
    let catalog = Arc::new(InMemoryGraphCatalog::new());
    let store = Arc::new(DefaultGraphStore::random(&RandomGraphConfig::seeded(84)).unwrap());
    catalog.set("world", Arc::clone(&store));
    let mut request = FormRequest::new(sample_program(), "astra");
    request.default_input = json!({"graphName": "world"});
    let first = server.prepare(request.clone(), catalog.clone()).unwrap();
    let first_id = FormRunId::new(&first.evaluation().vm_lifecycle.run_id);
    let refs = Arc::strong_count(&store);
    let second = server.prepare(request, catalog.clone()).unwrap();
    let second_id = FormRunId::new(&second.evaluation().vm_lifecycle.run_id);
    assert_ne!(first_id, second_id);
    assert_eq!(
        first.evaluation().linked_form_id,
        second.evaluation().linked_form_id
    );
    assert!(Arc::strong_count(&store) > refs);
    drop(second);
    assert_eq!(Arc::strong_count(&store), refs);
    assert!(server.inspect_run(&second_id).is_none());
    assert!(server.inspect_run(&first_id).is_none());
    assert!(server.task_daemon().jobs().is_empty());

    let print = first.run().unwrap();
    assert!(print.ok);
    assert_eq!(print.run_report.run_id, first_id);
    assert!(server.inspect_run(&second_id).is_none());
    assert_eq!(server.task_daemon().jobs().len(), 1);
}

#[test]
fn identical_graph_work_can_answer_to_different_form_contracts() {
    let server = FormServer::new();
    let catalog = Arc::new(InMemoryGraphCatalog::new());
    let store = DefaultGraphStore::random(&RandomGraphConfig::seeded(84)).unwrap();
    catalog.set("world", Arc::new(store));
    let mut request = FormRequest::new(sample_program(), "astra");
    request.default_input = json!({"graphName": "world", "outputGraphName": "ranked"});
    let plain = server.prepare(request.clone(), catalog.clone()).unwrap();
    request
        .program
        .form
        .morph
        .patterns
        .push("form.return".into());
    let contracted = server.prepare(request, catalog).unwrap();

    // Only the Form changed. Both workflows still have the same task contract.
    assert_ne!(
        plain.evaluation().linked_form_id,
        contracted.evaluation().linked_form_id
    );
    let a = plain.app_frame().task_frame().unwrap();
    let b = contracted.app_frame().task_frame().unwrap();
    assert!(Arc::ptr_eq(a.program().store(), b.program().store()));
    assert_eq!(a.task_name(), b.task_name());
    assert_eq!(a.return_contract(), b.return_contract());

    // Run them in reverse order. The default provider supplies no Dataset artifact.
    let checked = contracted.run().unwrap();
    let unchecked = plain.run().unwrap();
    assert!(checked.task_job_receipt.unwrap().succeeded);
    assert!(unchecked.task_job_receipt.unwrap().succeeded);
    assert!(!checked.ok);
    assert_eq!(
        checked
            .run_report
            .return_judgment
            .unwrap()
            .missing_evidence_kinds,
        ["dataset_artifact"]
    );
    assert!(unchecked.ok);
    assert!(unchecked.run_report.return_judgment.is_none());
}

#[test]
fn an_app_frame_can_hold_execution_intent_without_constituting_a_task() {
    let server = FormServer::new();
    let catalog = Arc::new(InMemoryGraphCatalog::new());
    let store = Arc::new(DefaultGraphStore::random(&RandomGraphConfig::seeded(84)).unwrap());
    catalog.set("world", Arc::clone(&store));
    let mut program = sample_program();
    program.form.morph.patterns = vec!["graphframe.determine".into(), "form.return".into()];
    program.application_forms.clear();
    program.selected_forms.clear();
    let mut request = FormRequest::new(program, "astra");
    request.default_input = json!({"graphName": "world"});

    let frame = server.prepare(request, catalog).unwrap();
    let intent = frame
        .graph_intent()
        .expect("GraphFrame determined the graph");
    assert!(Arc::ptr_eq(intent.store(), &store));
    assert!(frame.task_frame().is_none());
    let print = frame.run().unwrap();
    assert!(print.ok);
    assert_eq!(print.run_report.graph_plans.len(), 1);
    assert!(print.run_report.task_frames.is_empty());
    assert!(print.task_job_receipt.is_none());
    assert!(server.task_daemon().jobs().is_empty());
}

#[test]
fn repeated_task_declarations_share_one_intent_and_one_submission() {
    let server = FormServer::new();
    let catalog = Arc::new(InMemoryGraphCatalog::new());
    let store = DefaultGraphStore::random(&RandomGraphConfig::seeded(84)).unwrap();
    catalog.set("world", Arc::new(store));
    let mut program = sample_program();
    program.form.morph.patterns =
        vec!["graphframe.determine".into(), "taskframe.constitute".into()];
    program.application_forms.push(ApplicationForm::organon());
    program.selected_forms.push("organon".into());
    let mut request = FormRequest::new(program, "astra");
    request.default_input = json!({"graphName": "world"});

    let frame = server.prepare(request, catalog).unwrap();
    let task = frame.task_frame().unwrap();
    assert!(std::ptr::eq(frame.graph_intent().unwrap(), task.program()));
    let print = frame.run().unwrap();
    assert!(print.ok);
    let job = print.task_job_receipt.unwrap();
    assert_eq!(server.task_daemon().jobs().len(), 1);
    assert_eq!(print.run_report.task_jobs, vec![job.job_id]);
    let submissions: Vec<_> = print
        .operation_receipts
        .iter()
        .filter(|op| op.operation == "execute_task")
        .collect();
    assert_eq!(submissions.len(), 2);
    assert_ne!(
        submissions[0].operation_sequence,
        submissions[1].operation_sequence
    );
    let expected = format!("task-daemon:{}:submitted=true", job.task_name);
    assert!(submissions.iter().all(
        |op| op.status == FormVmOperationStatus::Executed && op.evidence_reference == expected
    ));
}

#[test]
fn form_server_rejects_invalid_operator_inputs_before_graph_determination() {
    let server = FormServer::new();
    let mut request = FormRequest::new(sample_program(), "astra");
    request.default_input = json!({"graphName": "absent"});
    request
        .op_inputs
        .insert("pagerank".into(), json!({"mode": 42}));

    // The catalog has no such graph. The request must fail in Form translation
    // before preparation tries to resolve it.
    let result = server.prepare(request, Arc::new(InMemoryGraphCatalog::new()));
    assert!(matches!(result, Err(FormServerError::Runtime(message))
        if message.contains("operator `pagerank` mode must be a name")));
    assert!(server.task_daemon().jobs().is_empty());
}

#[test]
fn a_contact_app_frame_needs_no_graph_or_daemon_job() {
    let server = FormServer::new();
    let catalog: Arc<dyn GraphCatalog> = Arc::new(InMemoryGraphCatalog::new());
    let mut program = sample_program().with_logic("MVC");
    program
        .sdsl
        .push(Specification::new("MVC".into(), None, HashMap::new()));
    program.form.morph.patterns = vec!["form.return".into()];
    program.application_forms = vec![ApplicationForm::new(
        "Contact".into(),
        "contacts".into(),
        vec!["email: string".into()],
        vec![],
        HashMap::new(),
    )];
    program.selected_forms = vec!["Contact".into()];
    let request = FormRequest::new(program, "astra");
    let abandoned = server
        .prepare(request.clone(), Arc::clone(&catalog))
        .unwrap();
    let abandoned_id = FormRunId::new(&abandoned.evaluation().vm_lifecycle.run_id);
    drop(abandoned);
    assert!(server.inspect_run(&abandoned_id).is_none());

    let frame = server.prepare(request, catalog).unwrap();
    assert_eq!(frame.logic_binding().unwrap().name, "MVC");
    assert!(frame.graph_intent().is_none() && frame.task_frame().is_none());
    let print = frame.run().unwrap();
    assert!(print.ok);
    assert_eq!(print.eval.selected_forms, ["Contact"]);
    assert!(print.task_job_receipt.is_none());
    assert!(server.task_daemon().jobs().is_empty());
    assert!(server.inspect_run(&print.run_report.run_id).is_some());
}

#[test]
fn a_form_naming_graph_operators_runs_them_through_the_triad() {
    let server = FormServer::new();
    let mut request = FormRequest::new(sample_program(), "form-test");
    request.default_input = json!({"graphName": "world"});
    let catalog = Arc::new(InMemoryGraphCatalog::new());
    catalog.set(
        "world",
        Arc::new(
            DefaultGraphStore::random(&RandomGraphConfig::seeded(84))
                .expect("random graph should build"),
        ),
    );

    let print = server.run(request, catalog).expect("the Form should run");

    assert_eq!(print.eval.patterns, vec!["base.normalize", "algo.pagerank"]);
    let implied = print
        .linked_form
        .link_report
        .bindings
        .iter()
        .filter(|binding| binding.rationale.starts_with("Implied"))
        .map(|binding| binding.pattern.as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        implied,
        vec!["graphframe.determine", "taskframe.constitute"]
    );
    assert_eq!(print.apply.skipped, vec!["base.normalize"]);
    assert_eq!(print.apply.executed.len(), 1);
    assert_eq!(print.apply.executed[0].op, "pagerank");
    assert_eq!(print.apply.executed[0].binding, crate::form::TASK_BINDING);
    assert!(print.apply.failed.is_empty());
    let receipt = print.task_job_receipt.as_ref().expect("a Task receipt");
    assert!(receipt.succeeded, "{:?}", receipt.error);
    assert_eq!(
        print.evaluation_slot.state,
        MonadicEvaluationState::Succeeded
    );
    assert_eq!(
        print.organic_unity.status,
        crate::form::OrganicUnityStatus::Coherent
    );
    assert!(print.ok);
    let managed = server
        .inspect_run(&print.run_report.run_id)
        .expect("completed Form run should be registered");
    assert_eq!(managed.linked_form_id, print.linked_form.form_id);
    assert_eq!(
        server.inspect_run_report(&print.run_report.run_id),
        Some(print.run_report)
    );
}

#[test]
fn a_form_without_its_graph_is_refused_before_anything_runs() {
    let error = FormServer::new()
        .run(
            FormRequest::new(sample_program(), "form-test"),
            Arc::new(InMemoryGraphCatalog::new()),
        )
        .unwrap_err();

    assert!(error.to_string().contains("graphName"));
}

#[test]
fn organon_form_executes_once_through_task_daemon_and_returns_receipt() {
    let program = ProgramSpec::new(
        FormShape::new(
            Shape::default(),
            Context::default(),
            Morph::new(vec!["algo.pagerank".to_string()]),
        ),
        Specification::new("form.organon".to_string(), None, HashMap::new()),
        vec![],
        vec![ApplicationForm::organon()],
        vec!["organon".to_string()],
    );
    let mut request = FormRequest::new(program, "form-test");
    request.default_input = json!({"graphName": "organon-runtime"});

    let catalog = Arc::new(InMemoryGraphCatalog::new());
    catalog.set(
        "organon-runtime",
        Arc::new(
            DefaultGraphStore::random(&RandomGraphConfig::seeded(84))
                .expect("random graph should build"),
        ),
    );

    let print = FormServer::new()
        .with_evidence_provider(Arc::new(TestEvidenceProvider))
        .run(request, catalog)
        .expect("Organon Form should execute through task daemon");

    let receipt = print
        .task_job_receipt
        .as_ref()
        .expect("TaskJob receipt should be returned");
    assert!(receipt.succeeded, "task failed: {:?}", receipt.error);
    assert_eq!(receipt.calls.len(), 1);
    assert_eq!(print.apply.executed.len(), 1);
    assert_eq!(print.apply.executed[0].binding, crate::form::TASK_BINDING);
    assert_eq!(print.run_report.task_jobs, vec![receipt.job_id.clone()]);
    let return_judgment = print
        .run_report
        .return_judgment
        .as_ref()
        .expect("returned Organon Form should include a return judgment");
    assert!(return_judgment.satisfied);
    assert!(return_judgment.missing_evidence_kinds.is_empty());
    assert!(print.run_report.return_contract.is_some());
    assert!(print.run_report.evidence_records.iter().any(|evidence| {
        evidence.kind == "task_job"
            && evidence.authority == crate::form::FormEvidenceAuthority::TaskDaemon
            && evidence.status == crate::form::FormEvidenceStatus::Observed
            && !evidence.body_embedded
    }));
    assert!(print.vm_lifecycle.events.iter().any(|event| matches!(
        &event.event,
        crate::form::FormVmLifecycleEventKind::TaskJobObserved { job_id, state }
            if job_id == &receipt.job_id && state == "succeeded"
    )));
    assert!(print.run_report.evidence_records.iter().any(|evidence| {
        evidence.kind == "task_component_count"
            && evidence.authority == crate::form::FormEvidenceAuthority::TaskDaemon
            && evidence.status == crate::form::FormEvidenceStatus::Observed
    }));
    assert!(print.run_report.evidence_records.iter().any(|evidence| {
        evidence.kind == "evidence_contract"
            && evidence.authority == crate::form::FormEvidenceAuthority::Dataset
            && evidence.status == crate::form::FormEvidenceStatus::Declared
    }));
    assert!(print.run_report.evidence_records.iter().any(|evidence| {
        evidence.kind == "dataset_artifact"
            && evidence.authority == crate::form::FormEvidenceAuthority::Dataset
            && evidence.status == crate::form::FormEvidenceStatus::Observed
            && evidence.reference.starts_with("dataset://form-runs/")
            && !evidence.body_embedded
    }));
    assert!(print
        .operation_receipts
        .iter()
        .any(|operation| operation.operation == "execute_task"
            && operation.status == crate::form::FormVmOperationStatus::Executed));
}

#[test]
fn organic_unity_check_reports_coherent_when_all_constraints_hold() {
    let eval = crate::form::FormEvalPrint {
        selected_forms: vec!["centrality".to_string()],
        patterns: vec!["algo.pagerank".to_string()],
    };

    let apply = crate::form::FormApplyPrint {
        executed: vec![crate::form::FormExecution {
            pattern: "algo.pagerank".to_string(),
            op: "pagerank".to_string(),
            binding: crate::form::TASK_BINDING.to_string(),
            response: json!({"ok": true}),
        }],
        failed: vec![],
        skipped: vec![],
    };

    let pre_eval = FormPreEvalTrace {
        given_forms: vec![GivenFormSevenFoldTrace {
            application_form: "centrality".to_string(),
            principle_shape: "principle.shape".to_string(),
            principle_context: "principle.context".to_string(),
            principle_morph: "principle.morph".to_string(),
            effect_entity: "entity::centrality".to_string(),
            effect_property: "property::centrality".to_string(),
            effect_aspect: "aspect::dataset://appearance/main".to_string(),
            monadic_evaluation: MonadicEvaluationState::Succeeded,
        }],
    };

    let report = crate::form::OrganicUnityReport::evaluate(
        &eval,
        &apply,
        &pre_eval,
        &MonadicEvaluationSlot {
            state: MonadicEvaluationState::Succeeded,
        },
        true,
    );

    assert_eq!(report.status, crate::form::OrganicUnityStatus::Coherent);
    assert!(report.reasons.is_empty());
}

#[test]
fn operators_name_their_shell_components() {
    use crate::form::operator_component;

    assert_eq!(operator_component("algo.pagerank"), "pagerank");
    assert_eq!(operator_component("algorithm.leiden"), "leiden");
    assert_eq!(operator_component("applications.algorithms.knn"), "knn");
    assert_eq!(
        operator_component("procedure.node_classification.train"),
        "node_classification.train"
    );
}

#[test]
fn a_session_runs_its_forms_on_the_projection_worlds_graph() {
    let projection = crate::form::RootProjectionContext::new("proj-1", "world_graph", "root-agent");
    let session = crate::form::FormSession::new(projection, "single-agent-a");
    let catalog = Arc::new(InMemoryGraphCatalog::new());
    catalog.set(
        "world_graph",
        Arc::new(
            DefaultGraphStore::random(&RandomGraphConfig::seeded(85))
                .expect("random graph should build"),
        ),
    );

    let print = FormServer::new()
        .run_in_session(&session, sample_program(), catalog)
        .expect("session execution should complete");

    assert_eq!(print.apply.executed.len(), 1);
    assert_eq!(print.task_job_receipt.unwrap().owner, "single-agent-a");
}

/// Two groups of six Nodes, each group fully linked, labelled by `cluster`.
fn clustered_store() -> Arc<DefaultGraphStore> {
    use crate::collections::dataframe::TableBuilder;
    use crate::collections::dataset::base_frame::graph_source::{
        GraphSources, LinkSource, NodeSource,
    };
    use crate::types::graph_store::GraphSnapshotIdentity;

    const GROUP: usize = 6;
    let ids = (0..2 * GROUP)
        .map(|i| format!("node-{i:02}"))
        .collect::<Vec<_>>();
    let clusters = (0..ids.len())
        .map(|i| (i / GROUP) as i64)
        .collect::<Vec<_>>();
    let nodes = TableBuilder::new()
        .with_string_column("id", &ids)
        .with_i64_column("cluster", &clusters)
        .build()
        .unwrap();
    let (mut link_ids, mut sources, mut targets) = (Vec::new(), Vec::new(), Vec::new());
    for (source, id) in ids.iter().enumerate() {
        let start = source / GROUP * GROUP;
        for offset in 1..GROUP {
            let target = start + (source + offset) % GROUP;
            link_ids.push(format!("{source}-{target}"));
            sources.push(id.clone());
            targets.push(ids[target].clone());
        }
    }
    let links = TableBuilder::new()
        .with_string_column("id", &link_ids)
        .with_string_column("source", &sources)
        .with_string_column("target", &targets)
        .build()
        .unwrap();
    GraphSources::new(
        NodeSource::from_lazy(nodes.lazy()).unwrap(),
        LinkSource::from_lazy(links.lazy()).unwrap(),
    )
    .collect_graph_store(GraphSnapshotIdentity::new("clusters", "test", 0))
    .unwrap()
    .store()
}

#[test]
fn one_form_accounts_for_analytic_synthetic_and_algorithm_calls() {
    use crate::task::ledger::TaskCallOutcome::{Completed, Failed, Skipped};

    let server = FormServer::new();
    let catalog = Arc::new(InMemoryGraphCatalog::new());
    catalog.set("clusters", clustered_store());
    let program = ProgramSpec::new(
        FormShape::new(
            Shape::default(),
            Context::default(),
            Morph::new(vec![
                "shell.analytics.gql".into(),
                "shell.node_classification.predict".into(),
                "algo.wcc".into(),
                "form.return".into(),
            ]),
        ),
        Specification::new("form.mixed-return".into(), None, HashMap::new()),
        vec![],
        vec![],
        vec![],
    );
    let mut request = FormRequest::new(program, "mixed-return");
    request.default_input = json!({"graphName": "clusters"});
    request.op_inputs = HashMap::from([
        (
            "analytics.gql".into(),
            json!({"query": "MATCH (a)-->(b) RETURN b.id"}),
        ),
        // An absent model fails during execution, after the independent query.
        (
            "node_classification.predict".into(),
            json!({"modelName": "absent"}),
        ),
    ]);

    let prepared = server.prepare(request, catalog).unwrap();
    let plan = prepared.task_frame().unwrap().program().component_plan();
    assert!(server.task_daemon().jobs().is_empty());
    let print = prepared.run().unwrap();
    let receipt = print.task_job_receipt.as_ref().unwrap();
    let expected = [
        ("analytics.gql", Some("analytic"), Completed),
        ("node_classification.predict", Some("synthetic"), Failed),
        ("wcc", None, Skipped),
    ];
    assert_eq!(plan.len(), expected.len());
    assert_eq!(receipt.calls.len(), expected.len());
    for (index, (name, intension, outcome)) in expected.into_iter().enumerate() {
        let planned = plan.iter().find(|call| call.index == index).unwrap();
        let actual = &receipt.calls[index];
        assert_eq!(planned.component, name);
        assert_eq!(planned.intension.as_deref(), intension);
        assert_eq!(actual.index, index);
        assert_eq!(actual.component, planned.component);
        assert_eq!(actual.mode, planned.mode);
        assert_eq!(actual.outcome, outcome);
    }
    assert!(!receipt.succeeded);
    assert!(receipt
        .error
        .as_deref()
        .is_some_and(|error| error.contains("mixed-return/absent")));
    assert!(!print.ok);
    assert_eq!(print.apply.failed.len(), 1);
    assert_eq!(
        print.apply.failed[0].pattern,
        "shell.node_classification.predict"
    );
    assert_eq!(print.apply.skipped, ["algo.wcc"]);
    assert!(!print.run_report.return_judgment.unwrap().satisfied);
}

#[test]
fn form_report_agrees_with_the_job_receipt_call_by_call() {
    use crate::procedures::pipelines::{
        AnyMap, LocalPipelinesProcedureFacade, PipelinesProcedureFacade,
    };
    use crate::task::ledger::TaskCallOutcome;
    use crate::types::user::User;

    const OWNER: &str = "form-call-agreement";
    const PIPELINE: &str = "form-call-agreement-recipe";
    let catalog: Arc<dyn GraphCatalog> = Arc::new(InMemoryGraphCatalog::new());
    catalog.set("clusters", clustered_store());

    let pipelines =
        LocalPipelinesProcedureFacade::for_graph_catalog(User::from(OWNER), Arc::clone(&catalog));
    let classification = pipelines.node_classification();
    classification.create_pipeline(PIPELINE);
    classification.add_node_property(
        PIPELINE,
        "fastRP",
        serde_json::from_value::<AnyMap>(json!({
            "mutateProperty": "embedding",
            "embeddingDimension": 8,
            "randomSeed": 42,
        }))
        .unwrap(),
    );
    classification.select_features(PIPELINE, json!(["embedding"]));
    classification.add_logistic_regression(PIPELINE, AnyMap::new());
    classification.configure_split(
        PIPELINE,
        serde_json::from_value::<AnyMap>(json!({"testFraction": 0.25, "validationFolds": 2}))
            .unwrap(),
    );

    let program = ProgramSpec::new(
        FormShape::new(
            Shape::default(),
            Context::default(),
            Morph::new(vec![
                "procedure.node_classification.train".into(),
                "procedure.node_classification.predict".into(),
                "algo.wcc".into(),
            ]),
        ),
        Specification::new("form.call-agreement".into(), None, HashMap::new()),
        vec![],
        vec![ApplicationForm::organon()],
        vec!["organon".into()],
    );
    let mut request = FormRequest::new(program, OWNER);
    request.default_input = json!({"graphName": "clusters", "concurrency": 1});
    request.op_inputs = HashMap::from([
        (
            "node_classification.train".into(),
            json!({
                "pipeline": PIPELINE,
                "modelName": "form-call-agreement-model",
                "targetProperty": "cluster",
                "metrics": ["ACCURACY"],
                "randomSeed": 42,
                "concurrency": 1,
            }),
        ),
        (
            "node_classification.predict".into(),
            json!({"modelName": "no-such-model", "concurrency": 1}),
        ),
    ]);

    let print = FormServer::new()
        .run(request, catalog)
        .expect("the Form should return even when a call fails");

    let receipt = print
        .task_job_receipt
        .as_ref()
        .expect("the Task receipt should be returned");
    assert_eq!(receipt.state, "failed");
    let outcomes = receipt
        .calls
        .iter()
        .map(|call| (call.component.as_str(), call.outcome))
        .collect::<Vec<_>>();
    assert_eq!(
        outcomes,
        vec![
            ("node_classification.train", TaskCallOutcome::Completed),
            ("node_classification.predict", TaskCallOutcome::Failed),
            ("wcc", TaskCallOutcome::Skipped),
        ]
    );

    let executed = print
        .apply
        .executed
        .iter()
        .map(|execution| {
            (
                execution.op.as_str(),
                execution.response["outcome"].as_str(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        executed,
        vec![
            ("node_classification.train", Some("completed")),
            ("node_classification.predict", Some("failed")),
        ]
    );
    let failed = print
        .apply
        .failed
        .iter()
        .map(|failure| failure.op.as_str())
        .collect::<Vec<_>>();
    assert_eq!(failed, vec!["node_classification.predict"]);
    assert_eq!(print.apply.skipped, vec!["algo.wcc"]);
    assert_eq!(
        print.apply.failed[0].response["detail"].as_str(),
        receipt.error.as_deref()
    );
    let judgment = print
        .run_report
        .return_judgment
        .as_ref()
        .expect("a failed run is still judged");
    assert!(!judgment.satisfied);
}

#[test]
fn a_mutating_form_persists_its_graph_under_the_output_name() {
    use crate::projection::eval::algorithm::ExecutionMode;
    use crate::types::graph_store::GraphStore;

    let store = Arc::new(
        DefaultGraphStore::random(&RandomGraphConfig::seeded(86))
            .expect("random graph should build"),
    );
    let catalog = Arc::new(InMemoryGraphCatalog::new());
    catalog.set("world", Arc::clone(&store));
    let mut request = FormRequest::new(sample_program(), "form-test");
    request.execution_mode = ExecutionMode::MutateNodeProperty;
    request.default_input = json!({"graphName": "world", "outputGraphName": "world-ranked"});
    request.op_inputs = HashMap::from([("pagerank".into(), json!({"mutateProperty": "rank"}))]);

    let print = FormServer::new()
        .run(request, catalog.clone())
        .expect("the Form should run");

    let receipt = print.task_job_receipt.as_ref().expect("a Task receipt");
    assert!(receipt.succeeded, "{:?}", receipt.error);
    assert_eq!(receipt.persisted_graph.as_deref(), Some("world-ranked"));
    let ranked = catalog.get("world-ranked").expect("the persisted graph");
    assert!(ranked.has_node_property("rank"));
    assert!(!store.has_node_property("rank"));
    assert!(!catalog.get("world").unwrap().has_node_property("rank"));
    // The catalog write is the Form Server's own activity, and its evidence.
    assert!(print.run_report.evidence_records.iter().any(|evidence| {
        evidence.kind == "graph_catalog_entry"
            && evidence.reference == "world-ranked"
            && evidence.authority == crate::form::FormEvidenceAuthority::FormServer
    }));
    assert!(!receipt
        .trace
        .iter()
        .any(|line| line.contains("evidence graph_catalog_entry")));
}

mod oculus {
    use super::*;
    use crate::collections::dataframe::GDSDataFrame;
    use crate::collections::dataset::core::bus::ConceptEnvelope;
    use crate::collections::dataset::core::{
        DatasetConcept, DatasetEmpiricalConcept, DatasetOrb, DatasetPluginOperation as Op,
        DatasetPluginPayload, DatasetPluginRequest, DatasetPluginValidationRequest,
        DatasetRationalConcept,
    };
    use crate::collections::dataset::oculus::OculusHandle;
    use crate::collections::graphframe::feature_grammar::GraphFeatureGrammarForm;
    use crate::collections::graphframe::plugins::{
        GraphFeatureGrammarPlugin, GRAPH_FEATURE_GRAMMAR_LANGUAGE_ID,
        GRAPH_FEATURE_GRAMMAR_PLUGIN_ID,
    };
    use crate::shell::OculusPipeline;
    use crate::task::ledger::TaskCallOutcome;

    const ARTIFACT: &str = "graph-feature-grammar:links";

    fn envelope(id: &str, operation: Op, name: &str) -> ConceptEnvelope {
        let mut request = DatasetPluginRequest::new(
            GRAPH_FEATURE_GRAMMAR_PLUGIN_ID,
            operation,
            DatasetConcept::new(
                DatasetRationalConcept::new("links", vec!["weight".into()], "inspect"),
                DatasetEmpiricalConcept::new("edges", "graph", "grammar"),
            ),
            DatasetPluginValidationRequest::new(
                GRAPH_FEATURE_GRAMMAR_LANGUAGE_ID,
                id,
                DatasetPluginPayload::typed(GraphFeatureGrammarForm::new(name, "v1")),
            ),
        );
        if operation == Op::Compile {
            request = request.with_output_artifact(ARTIFACT);
        }
        if id == "review" {
            request = request.with_input_artifact(ARTIFACT);
        }
        ConceptEnvelope::new("links-concept", request).with_revision(3_u64)
    }

    fn pipeline(envelopes: impl IntoIterator<Item = ConceptEnvelope>) -> OculusPipeline {
        let mut dataset =
            DatasetOrb::new(GDSDataFrame::new(polars::df!("edge" => ["a->b"]).unwrap()));
        OculusHandle::new()
            .register_plugin(&mut dataset, Arc::new(GraphFeatureGrammarPlugin::new()))
            .unwrap();
        OculusPipeline::new(dataset, envelopes).unwrap()
    }

    fn form(steps: &[(&str, &str)]) -> FormRequest {
        let program = ProgramSpec::new(
            FormShape::new(
                Shape::default(),
                Context::default(),
                Morph::new(
                    steps
                        .iter()
                        .map(|(op, _)| format!("procedure.oculus.{op}"))
                        .collect(),
                ),
            ),
            Specification::new("test.oculus".into(), None, HashMap::new()),
            vec![],
            vec![ApplicationForm::organon()],
            vec!["organon".into()],
        );
        let mut request = FormRequest::new(program, "oculus");
        request.default_input = json!({"graphName": "links"});
        for (op, id) in steps {
            request
                .op_inputs
                .insert(format!("oculus.{op}"), json!({"workflow": id}));
        }
        request
    }

    fn catalog() -> Arc<dyn GraphCatalog> {
        let catalog = Arc::new(InMemoryGraphCatalog::new());
        catalog.set(
            "links",
            Arc::new(DefaultGraphStore::random(&RandomGraphConfig::seeded(5)).unwrap()),
        );
        catalog
    }

    #[test]
    fn calls_share_artifacts_within_one_job_only() {
        let server = FormServer::new();
        let plan = form(&[("compile", "build"), ("validate", "review")]);
        let inputs = pipeline([
            envelope("build", Op::Compile, "links"),
            envelope("review", Op::Validate, "links"),
        ]);
        for _ in 0..2 {
            let (print, dataset) = server
                .run_with_oculus(plan.clone(), catalog(), inputs.clone())
                .unwrap();
            let job = print.task_job_receipt.unwrap();
            assert!(job.succeeded, "{:?}", job.error);
            assert!(dataset.unwrap().artifact(ARTIFACT).is_some());
            assert_eq!(job.calls.len(), 2);
            assert_eq!(
                job.pipeline_outputs[0].rows["artifactIds"],
                json!([ARTIFACT])
            );
            let review = &job.pipeline_outputs[1].rows;
            assert_eq!(review["correlationId"], "links-concept");
            assert_eq!(review["revision"], 3);
            assert_eq!(review["judgment"], "admitted");
        }
        let job = server
            .run(plan, catalog())
            .unwrap()
            .task_job_receipt
            .unwrap();
        assert!(!job.succeeded);
        assert!(job.error.unwrap().contains("no Analytics pipeline bound"));
    }

    #[test]
    fn the_job_computes_producers_first_and_the_form_keeps_operator_identity() {
        let server = FormServer::new();
        let (print, dataset) = server
            .run_with_oculus(
                form(&[("validate", "review"), ("compile", "build")]),
                catalog(),
                pipeline([
                    envelope("review", Op::Validate, "links"),
                    envelope("build", Op::Compile, "links"),
                ]),
            )
            .unwrap();
        let job = print.task_job_receipt.unwrap();
        assert!(job.succeeded, "{:?}", job.error);
        let snapshot = crate::applications::services::task_monitor::snapshot(server.task_daemon());
        let observed = &snapshot["data"]["jobs"][0];
        assert_eq!(
            observed["gdsl"],
            json!({
                "version": 1, "componentCount": 2,
                "components": [
                    {"index":1, "component":"oculus.compile", "mode":"stream",
                     "intension":"analytic", "requires":[]},
                    {"index":0, "component":"oculus.validate", "mode":"stream",
                     "intension":"analytic", "requires":[1]}
                ]
            })
        );
        assert_eq!(
            observed["graphStore"]["input"],
            observed["graphStore"]["output"]
        );
        for private in [ARTIFACT, "links-concept", "review"] {
            assert!(!observed.to_string().contains(private));
        }
        let calls = server.task_daemon().jobs()[0].calls();
        assert_eq!(calls.iter().map(|c| c.index).collect::<Vec<_>>(), [1, 0]);
        assert_eq!(calls[0].component, "oculus.compile");
        assert_eq!(job.calls[0].component, "oculus.validate");
        assert_eq!(job.pipeline_outputs[0].rows["workflow"], "review");
        assert_eq!(
            job.pipeline_outputs[1].rows["artifactIds"],
            json!([ARTIFACT])
        );
        assert!(dataset.unwrap().artifact(ARTIFACT).is_some());
    }

    #[test]
    fn an_out_of_order_failure_is_charged_to_the_producer() {
        // The plugin produces a differently named artifact. The compile call
        // cannot fulfill its declared output and review must never run.
        let (print, dataset) = FormServer::new()
            .run_with_oculus(
                form(&[("validate", "review"), ("compile", "build")]),
                catalog(),
                pipeline([
                    envelope("review", Op::Validate, "links"),
                    envelope("build", Op::Compile, "other"),
                ]),
            )
            .unwrap();
        assert_eq!(print.apply.failed[0].op, "oculus.compile");
        assert_eq!(print.apply.skipped, ["procedure.oculus.validate"]);
        let job = print.task_job_receipt.unwrap();
        assert_eq!(job.calls[0].outcome, TaskCallOutcome::Skipped);
        assert_eq!(job.calls[1].outcome, TaskCallOutcome::Failed);
        assert!(dataset.is_none());
    }

    #[test]
    fn a_bound_task_frame_runs_on_a_fresh_shell() {
        use crate::collections::graphframe::{GraphFrame, GraphProcedureExpr};
        use crate::projection::eval::algorithm::ExecutionMode;
        use crate::shell::{PipelineIntension, PipelineObject};
        use crate::task::concurrency::TerminationFlag;
        use crate::task::runtime::TaskFrameKind;

        let graphs = catalog();
        let step = |op, workflow: &str| {
            GraphProcedureExpr::new(op, ExecutionMode::Stream).with_input("workflow", workflow)
        };
        let task = GraphFrame::from_store(graphs.get("links").unwrap())
            .unwrap()
            .plan()
            .with_oculus(pipeline([
                envelope("review", Op::Validate, "links"),
                envelope("build", Op::Compile, "links"),
            ]))
            .procedure(step("oculus.validate", "review"))
            .procedure(step("oculus.compile", "build"))
            .compile_task_frame(1)
            .unwrap();
        let graph = task.program().pipeline_graph();
        assert_eq!(graph.dependencies().edges(), [(0, 1)]);
        assert_eq!(
            graph.nodes()[0].component.intension(),
            Some(PipelineIntension::Analytic)
        );
        assert_eq!(
            graph.nodes()[0].inputs,
            [PipelineObject::DatasetArtifact(ARTIFACT.into())]
        );
        let compute = &task.workflow().frames()[1];
        assert_eq!(compute.image_spec().kind(), TaskFrameKind::MachineLearning);
        assert_eq!(compute.steps()[0], "graphframe.procedure.oculus.compile");
        let returned = FormServer::new()
            .run_graph(task, "oculus", graphs, TerminationFlag::running_true())
            .unwrap();
        let run = returned.receipt.output().unwrap();
        assert!(run.dataset.as_ref().unwrap().artifact(ARTIFACT).is_some());
    }

    #[test]
    fn evidence_collection_failure_closes_the_form_and_retains_the_successful_job() {
        use std::sync::OnceLock;

        #[derive(Default)]
        struct Unavailable(OnceLock<FormEvidenceCollectionRequest>);

        impl FormEvidenceProvider for Unavailable {
            fn collect(
                &self,
                request: &FormEvidenceCollectionRequest,
            ) -> Result<Vec<FormVmEvidenceRef>, String> {
                self.0.set(request.clone()).unwrap();
                Err("offline".into())
            }
        }

        let provider = Arc::new(Unavailable::default());
        let server = FormServer::new().with_evidence_provider(provider.clone());
        let request = form(&[("compile", "build")]);
        let ready = server.evaluate(request.program.clone()).unwrap();
        assert_eq!(
            ready.vm_lifecycle.outcome,
            FormVmOutcome::ReadyForEvaluation
        );
        assert!(server.task_daemon().jobs().is_empty());

        let error = server
            .run_with_oculus(
                request,
                catalog(),
                pipeline([envelope("build", Op::Compile, "links")]),
            )
            .unwrap_err();
        assert!(matches!(error, FormServerError::Runtime(message) if message.contains("offline")));
        let observed = provider.0.get().unwrap();
        let job_id = observed.task_job_id.clone().unwrap();
        let job = server.task_daemon().status(&job_id.clone().into()).unwrap();
        assert_eq!(job.state, crate::task::job::TaskJobState::Succeeded);
        let report = server.inspect_run_report(&observed.run_id).unwrap();
        assert_eq!(report.control_state, FormControlState::Returned);
        assert_eq!(report.outcome, FormVmOutcome::Failed);
        assert_eq!(
            report.terminal_disposition,
            FormTerminalDisposition::ReturnContractFailed
        );
        assert_eq!(report.task_jobs, [job_id]);
        let judgment = report.return_judgment.unwrap();
        assert!(judgment.execution_succeeded);
        assert!(!judgment.satisfied);
        assert!(judgment.rationale.contains("evidence collection failed"));
    }

    #[test]
    fn a_refused_grammar_is_a_completed_call_without_an_artifact() {
        let (print, dataset) = FormServer::new()
            .run_with_oculus(
                form(&[("materialize", "invalid")]),
                catalog(),
                pipeline([envelope("invalid", Op::Materialize, "")]),
            )
            .unwrap();
        let job = print.task_job_receipt.unwrap();
        assert!(job.succeeded);
        assert_eq!(job.calls[0].outcome, TaskCallOutcome::Completed);
        assert_eq!(job.calls[0].detail.as_deref(), Some("Analytics refused"));
        let receipt = &job.pipeline_outputs[0].rows;
        assert_eq!(receipt["judgment"], "refused");
        assert!(!receipt["diagnostics"].as_array().unwrap().is_empty());
        assert_eq!(dataset.unwrap().artifacts().len(), 1);
    }

    #[test]
    fn preflight_rejects_a_mismatched_workflow_before_compiling() {
        let (print, dataset) = FormServer::new()
            .run_with_oculus(
                form(&[("compile", "build"), ("execute", "build")]),
                catalog(),
                pipeline([envelope("build", Op::Compile, "links")]),
            )
            .unwrap();
        let job = print.task_job_receipt.unwrap();
        assert!(!job.succeeded);
        assert_eq!(job.calls[0].outcome, TaskCallOutcome::Skipped);
        assert_eq!(job.calls[1].outcome, TaskCallOutcome::Failed);
        assert_eq!(print.apply.failed.len(), 1);
        assert_eq!(print.apply.failed[0].op, "oculus.execute");
        assert!(dataset.is_none());
    }
}

#[test]
fn agent_catalog_binds_before_run_and_shares_only_published_graphs() {
    use crate::applications::services::ApplicationServer;
    use crate::types::graph_store::DatabaseId;

    let host = ApplicationServer::new();
    let agent = host.agent("astra");
    assert!(Arc::ptr_eq(&agent, &host.agent("astra")));
    let db = DatabaseId::new("demo");
    let catalog = agent.catalog(&db);
    let original = clustered_store();
    catalog.publish_graph("contacts", original.clone());
    let mut request = FormRequest::new(sample_program(), "astra");
    request.default_input = json!({"graphName":"contacts", "outputGraphName":"ranked"});
    let server = agent.form_server();
    assert!(server
        .prepare_in(request.clone(), host.agent("bea").catalog(&db))
        .is_err());
    let prepared = server.prepare_in(request.clone(), catalog.clone()).unwrap();
    let replacement = Arc::new(DefaultGraphStore::random(&RandomGraphConfig::seeded(84)).unwrap());
    agent
        .catalog(&db)
        .publish_graph("contacts", replacement.clone());
    assert!(Arc::ptr_eq(
        prepared.graph_intent().unwrap().store(),
        &original
    ));
    let fresh = server.prepare_in(request, catalog.clone()).unwrap();
    assert!(Arc::ptr_eq(
        fresh.graph_intent().unwrap().store(),
        &replacement
    ));
    drop(fresh);
    assert!(host.task_daemon().jobs().is_empty());

    let print = prepared.run().unwrap();
    assert!(print.task_job_receipt.unwrap().succeeded);
    let ranked = host
        .agent("astra")
        .catalog(&db)
        .graphs()
        .get("ranked")
        .unwrap();
    assert!(Arc::ptr_eq(&ranked, &original));
    let preview = |user: &str, database: &str| {
        host.dispatch(&json!({
        "facade":"form_eval", "op":"preview", "user":{"username":user},
        "databaseId":database, "graphName":"ranked", "program":{"morph":{"patterns":["algo.wcc"]}}
    }))
    };
    assert_eq!(preview("astra", "demo")["ok"], true);
    assert_eq!(preview("astra", "other")["ok"], false);
    assert_eq!(preview("bea", "demo")["ok"], false);
    assert_eq!(host.task_daemon().jobs().len(), 1);
}

#[test]
fn a_recipe_trains_a_model_that_another_form_can_use_in_the_same_agent() {
    use crate::applications::services::ApplicationServer;
    use crate::procedures::pipelines::{AnyMap, PipelinesProcedureFacade};
    use crate::types::graph_store::DatabaseId;
    use serde_json::Value;

    let host = ApplicationServer::new();
    let db = DatabaseId::new("training");
    let catalog = host.agent("astra").catalog(&db);
    catalog.publish_graph("clusters", clustered_store());
    let pipelines = catalog.pipelines();
    let classification = pipelines.node_classification();
    classification.create_pipeline("recipe");
    classification.add_node_property(
        "recipe",
        "fastRP",
        serde_json::from_value(json!({
            "mutateProperty":"embedding", "embeddingDimension":8, "randomSeed":42
        }))
        .unwrap(),
    );
    classification.select_features("recipe", json!(["embedding"]));
    classification.add_logistic_regression("recipe", AnyMap::new());
    classification.configure_split(
        "recipe",
        serde_json::from_value(json!({
            "testFraction":0.25, "validationFolds":2
        }))
        .unwrap(),
    );
    let inspect = |user: &str, database: &str| {
        let response = host.dispatch(&json!({"facade":"form_eval", "op":"catalog",
            "user":{"username":user}, "databaseId":database}));
        response["data"]["entries"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["type"] == "model" || e["type"] == "recipe")
            .map(|e| e["name"].clone())
            .collect::<Vec<Value>>()
    };
    assert_eq!(inspect("astra", "training"), [json!("recipe")]);
    assert!(host.task_daemon().jobs().is_empty());
    let run = |operation: &str, config: Value| {
        let response = host.dispatch(&json!({
            "facade":"form_eval", "op":"evaluate", "user":{"username":"astra"},
            "databaseId":"training", "graphName":"clusters",
            "program":{"morph":{"patterns":[format!("shell.{operation}"), "form.return"]}},
            "opInputs":{(operation): config}
        }));
        assert_eq!(
            response["data"]["proof"]["programForm"]["task_job_receipt"]["state"], "succeeded",
            "{response}"
        );
    };
    run(
        "node_classification.train",
        json!({
            "pipeline":"recipe", "modelName":"groups", "targetProperty":"cluster",
            "metrics":["ACCURACY"], "randomSeed":42, "concurrency":1
        }),
    );
    assert_eq!(
        inspect("astra", "training"),
        [json!("groups"), json!("recipe")]
    );
    assert_eq!(inspect("astra", "other"), inspect("astra", "training"));
    assert!(inspect("bea", "training").is_empty());
    run(
        "node_classification.predict",
        json!({"modelName":"groups", "concurrency":1}),
    );
    assert_eq!(host.task_daemon().jobs().len(), 2);
}
