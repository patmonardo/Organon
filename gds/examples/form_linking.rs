//! What does linking make of a Form?
//!
//! A Form names its work as patterns. The linker lowers each pattern into a
//! typed FormVM operation, or keeps it as a deferred compatibility pattern
//! when nothing executes it. A Form that names graph operators runs them
//! through GraphFrame and TaskFrame, so linking adds the operations that
//! determine the graph and constitute the task when the Form does not declare
//! them. A Form that selects the Organon ApplicationForm declares them itself.
//!
//! Nothing runs here: `FormServer::evaluate` only evaluates.
//!
//! Run with `cargo run -p gds --example form_linking`.

use std::collections::HashMap;

use gds::form::{
    ApplicationForm, Context, FormLinkBindingStatus, FormServer, FormShape, Morph, ProgramSpec,
    Shape, Specification,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server = FormServer::new();

    println!("1. A Form that only names its operators.");
    let plain = program(vec!["base.normalize", "algo.pagerank", "algo.wcc"], vec![]);
    let evaluated = server.evaluate(plain)?;
    for binding in &evaluated.link_report.bindings {
        let status = match binding.status {
            FormLinkBindingStatus::Linked => "linked",
            FormLinkBindingStatus::DeferredCompatibility => "deferred",
        };
        println!(
            "  {:<22} {status:<9} {}",
            binding.pattern, binding.rationale
        );
    }
    let implied: Vec<_> = evaluated
        .link_report
        .bindings
        .iter()
        .filter(|binding| binding.rationale.starts_with("Implied"))
        .map(|binding| binding.pattern.as_str())
        .collect();
    assert_eq!(implied, ["graphframe.determine", "taskframe.constitute"]);
    assert_eq!(evaluated.link_report.deferred_patterns, ["base.normalize"]);

    println!("\n2. The same operators under the Organon ApplicationForm.");
    let organon = program(
        vec!["algo.pagerank", "algo.wcc"],
        vec![ApplicationForm::organon()],
    );
    let evaluated = server.evaluate(organon)?;
    for operation in &evaluated.vm_operations {
        println!(
            "  #{} {:?}{}",
            operation.sequence,
            operation.kind,
            operation
                .source_pattern
                .as_deref()
                .map(|pattern| format!("  ← {pattern}"))
                .unwrap_or_default()
        );
    }
    assert!(evaluated
        .link_report
        .bindings
        .iter()
        .all(|binding| !binding.rationale.starts_with("Implied")));
    println!(
        "\nThe linked Form {} is ready: {:?}.",
        evaluated.linked_form_id, evaluated.vm_lifecycle.state
    );

    println!("\n3. A Contact Form selects MVC as its SDSL.");
    let contact = ApplicationForm::new(
        "Contact".into(),
        "contacts".into(),
        vec!["email: string".into()],
        vec![],
        HashMap::new(),
    );
    let mut form = program(vec!["form.return"], vec![contact]).with_logic("MVC");
    form.sdsl.push(Specification::new(
        "MVC".into(),
        Some("1".into()),
        HashMap::new(),
    ));
    let evaluated = server.evaluate(form)?;
    let binding = evaluated
        .link_report
        .logic_binding
        .expect("MVC was selected");
    let feature = evaluated
        .executable
        .features
        .by_id(&binding.source_feature)
        .unwrap();
    assert_eq!(feature.value, binding.name);
    assert_eq!(evaluated.plan.patterns, ["form.return"]);
    println!(
        "  Contact selects {} through {}",
        binding.name, feature.source
    );
    Ok(())
}

fn program(patterns: Vec<&str>, application_forms: Vec<ApplicationForm>) -> ProgramSpec {
    let selected = application_forms
        .iter()
        .map(|form| form.name.clone())
        .collect();
    ProgramSpec::new(
        FormShape::new(
            Shape::default(),
            Context::default(),
            Morph::new(patterns.into_iter().map(str::to_string).collect()),
        ),
        Specification::new("lesson.linking".into(), None, HashMap::new()),
        vec![],
        application_forms,
        selected,
    )
}
