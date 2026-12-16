//! A source-grounded Oculus request that produces and saves a Learning stage.
//!
//! Use --record by itself to compare two premises for Doctrine 037.
//! Run directly or through a Form and its TaskFrame:
//! `cargo run -p gds --example dataset_dsl_oculus -- [--taskframe] [new-output-directory]`.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::core::folder::FrameFolder;
use gds::collections::dataset::core::{
    DatasetArtifactKind, DatasetArtifactProfile, DatasetConcept, DatasetEmpiricalConcept,
    DatasetLanguagePlugin, DatasetPluginArtifact, DatasetPluginCapabilities, DatasetPluginError,
    DatasetPluginErrorClass, DatasetPluginOperation, DatasetPluginPayload, DatasetPluginRequest,
    DatasetPluginResponse, DatasetPluginValidationReport, DatasetPluginValidationRequest,
    DatasetRationalConcept,
};
use gds::collections::dataset::corpus::{DocumentSection, Span, SpanUnit};
use gds::collections::dataset::feature::featstruct::parse_featstruct;
use gds::collections::dataset::language::{module::FeatureJudgment, Structure};
use gds::collections::dataset::logic::Logic;
use gds::collections::dataset::meta_frame::MetaFrame;
use gds::collections::dataset::model::builder::FormBuilder;
use gds::collections::dataset::oculus::OculusHandle;
use gds::collections::dataset::prelude::*;
use serde_json::json;

const WORKFLOW: &str = "document-subsort";
const OUTPUT: &str = "document-judgments";
const MODEL: &str = "model:animals";
const PLAN: &str = "plan:document-judgments";

struct DocumentSubsort {
    output: PathBuf,
}

impl DatasetLanguagePlugin for DocumentSubsort {
    fn plugin_id(&self) -> &'static str {
        "analytics.example.document-subsort"
    }

    fn language_id(&self) -> &'static str {
        "rust"
    }

    fn capabilities(&self) -> DatasetPluginCapabilities {
        DatasetPluginCapabilities::new(vec![DatasetPluginOperation::Execute]).with_polars_lazy(true)
    }

    fn validate(
        &self,
        request: &DatasetPluginValidationRequest,
    ) -> Result<DatasetPluginValidationReport, DatasetPluginError> {
        if request.language_id != self.language_id()
            || request.workflow_id != WORKFLOW
            || request.payload.downcast_ref::<Corpus>().is_none()
        {
            return Err(DatasetPluginError::new(
                DatasetPluginErrorClass::InvalidPayload,
                "document-subsort requires a Rust request carrying a Corpus",
            ));
        }
        Ok(DatasetPluginValidationReport::success(
            self.plugin_id(),
            "Corpus supplied for Document judgments",
        ))
    }

    fn execute(
        &self,
        request: &DatasetPluginRequest,
    ) -> Result<DatasetPluginResponse, DatasetPluginError> {
        let report = self.validate(&request.validation)?;
        let corpus = request
            .validation
            .payload
            .downcast_ref::<Corpus>()
            .expect("validated Corpus payload");
        evaluate(corpus.clone(), &self.output, report).map_err(|error| {
            DatasetPluginError::new(DatasetPluginErrorClass::PluginExecution, error.to_string())
        })
    }
}

struct AnimalStudy {
    frame: LogicFrame,
    premise: FeatureJudgment,
    conclusion: FeatureJudgment,
    some: bool,
    all: bool,
}

fn analyze(
    corpus: Corpus,
    sort: &'static str,
    symbol: &str,
) -> Result<AnimalStudy, Box<dyn Error>> {
    let feature = format!("is_{sort}");
    let mut form = FormBuilder::new();
    form.root_sort("mammal")?;
    form.sort_under("dog", "mammal")?;
    form.sort_under("cat", "mammal")?;
    form.license_sort("text", "mammal")?;
    let form = form.build()?;
    let model = ModelSpec {
        id: ModelId(MODEL.into()),
        kind: ModelKind::FeatureModel,
        input: ModelView::Features,
        output: ModelView::Features,
        description: None,
    };
    let judgment = |name: &str, value: &'static str, mark: &str| {
        parse_featstruct(mark)
            .map_err(|error| error.message().to_owned())
            .map(|structure| {
                JudgmentInput::optional(
                    Feature::additive(name, col("text").eq(lit(value))),
                    structure,
                )
                .of_each_row()
            })
    };
    let plan = Plan::from_dataset(corpus.dataset().clone())
        .named(PLAN)
        .filter(col(&feature).is_not_null());
    let meta = MetaFrame::build(
        model,
        None,
        vec![
            judgment(&feature, sort, &format!("[text='{sort}']"))?,
            judgment("is_bird", "bird", "[text='bird']")?,
        ],
        plan,
    )?
    .with_schema(form.clone());
    let mut frame = LogicFrame::open(corpus, meta, &PlanEnv::new(), EvalMode::Fit)?;
    let target = frame.structure_from_feature(&feature)?;
    let interpretation = target.interpret_unary(symbol)?;
    let check = |quantifier: &str| {
        let sentence = format!("{quantifier} x.{symbol}(x)");
        let answer = Logic::satisfies_unary(&interpretation, &sentence)?;
        println!("{sentence}: {answer}");
        Ok::<_, Box<dyn Error>>(answer)
    };
    let some = check("exists")?;
    let all = check("all")?;
    let mammal = Structure::new(
        parse_featstruct("[text='mammal']").map_err(|error| error.message().to_owned())?,
    );
    assert_eq!(Logic::evaluate_structure(&form, &target, &mammal)?, target);

    let module = format!("{sort}s");
    let premise = target.module(&module).ok_or("missing premise")?;
    assert!(frame.admit_modules(vec![premise.clone()])?.is_empty());
    let conclusion = frame.infer_feature_subsort(&module, "mammal", "mammals", "is_mammal")?;
    assert!(frame
        .admit_modules(vec![premise, conclusion.clone()])?
        .is_empty());
    Ok(AnimalStudy {
        frame,
        premise: target.feature_judgment().ok_or("missing judgment")?.clone(),
        conclusion: conclusion
            .feature_judgment()
            .ok_or("missing conclusion")?
            .clone(),
        some,
        all,
    })
}

// The bound Shell workflow still uses the dog premise. Only the recording
// compares a second, independent fit on the same Corpus.
fn record(corpus: Corpus) -> Result<(), Box<dyn Error>> {
    let sources = corpus.document_witnesses()?;
    let documents = corpus
        .document_texts()?
        .into_iter()
        .map(|(id, text)| json!({"id": id, "text": text, "source": sources[&id]}))
        .collect::<Vec<_>>();
    let mut runs = serde_json::Map::new();
    for (sort, symbol) in [("dog", "Dog"), ("cat", "Cat")] {
        let study = analyze(corpus.clone(), sort, symbol)?;
        let refused = study
            .frame
            .realized()
            .ok_or("missing fit")?
            .admission()
            .refused();
        assert_eq!(refused.len(), 1);
        runs.insert(sort.into(), json!({
            "premise": study.premise, "conclusion": study.conclusion,
            "predicate": symbol, "some": study.some, "all": study.all,
            "refusal": {"feature": refused[0].feature, "reason": refused[0].reason.as_str(), "ground": refused[0].ground},
        }));
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/collections/dataset/dataset_oculus/document-subsort.json");
    let value = json!({"documents": documents, "runs": runs, "plan": PLAN});
    std::fs::write(&path, serde_json::to_string_pretty(&value)? + "\n")?;
    println!("Recorded {}", path.display());
    Ok(())
}

fn evaluate(
    corpus: Corpus,
    output: &Path,
    report: DatasetPluginValidationReport,
) -> Result<DatasetPluginResponse, Box<dyn Error>> {
    let passage = corpus.resolve_section(
        "01-dog.txt",
        &DocumentSection {
            fileid: "01-dog.txt".into(),
            span: Span::new(0, 3, SpanUnit::Char),
        },
    )?;
    let passage_source = passage.source.as_str().to_owned();
    let passage_text = passage.text.to_owned();
    assert_eq!((corpus.document_count(), corpus.source_count()), (3, 2));

    let AnimalStudy {
        frame,
        conclusion: judgment,
        ..
    } = analyze(corpus, "dog", "Dog")?;
    let mut rows = String::from("fileid\tis_mammal\n");
    for (fileid, value) in &judgment.values {
        rows.push_str(&format!(
            "{fileid}\t{}\n",
            value.as_deref().unwrap_or("undetermined")
        ));
    }
    assert_eq!(
        rows,
        include_str!("../fixtures/collections/dataset/dataset_oculus/expected-mammal.tsv")
    );

    let base = frame.dyad().appearance();
    let stage = frame.realized().expect("completed stage");
    let refused = stage.admission().refused();
    assert_eq!(refused.len(), 1);
    assert_eq!(refused[0].feature, "is_bird");
    assert_eq!(refused[0].reason.as_str(), "inappropriate");

    let folder = FrameFolder::open(output)?;
    let index = folder.write_logic_frame(&frame)?;
    let saved = folder.read_base(index)?;
    assert_eq!(saved.fingerprint(), base.fingerprint());
    assert_ne!(
        saved.link().lazyframe().plan().kinds(),
        saved.path().plan().kinds()
    );

    let resumed = folder.resume_logic()?;
    let next = resumed.then(
        frame.dyad().determination().essence().spec.clone(),
        vec![JudgmentInput::contingent(Feature::additive(
            "has_dog_judgment",
            col("is_dog").is_not_null(),
        ))],
        |plan| plan.named("plan:review-judgments"),
        &PlanEnv::new(),
        EvalMode::Fit,
    )?;
    let next_index = folder.write_logic_frame(&next)?;
    folder.verify()?;
    let final_base = folder.read_base(next_index)?;

    Ok(DatasetPluginResponse::new(
        DatasetPluginOperation::Execute,
        report
            .with_fact("passage", passage_text)
            .with_fact("source", passage_source)
            .with_fact("structure", "dog unified with mammal to dog")
            .with_fact(
                "refusal",
                format!("{}: {}", refused[0].feature, refused[0].ground),
            )
            .with_fact("conclusion", rows),
    )
    .with_artifact(DatasetPluginArtifact::new(
        OUTPUT,
        final_base.into_dataframe(),
        DatasetArtifactProfile::new(DatasetArtifactKind::Corpus),
    )))
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args_os().skip(1).peekable();
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/collections/dataset/dataset_oculus/sources");
    let corpus = Corpus::from_folder(fixture)?;
    if args.next_if(|arg| arg == "--record").is_some() {
        if args.next().is_some() {
            return Err("--record takes no other arguments".into());
        }
        return record(corpus);
    }
    let taskframe = args.next_if(|arg| arg == "--taskframe").is_some();
    let output = args.next().map(PathBuf::from).unwrap_or_else(|| {
        std::env::temp_dir().join(format!("organon-documents-{}", uuid::Uuid::new_v4()))
    });
    if args.next().is_some() {
        return Err(
            "usage: dataset_dsl_oculus [--taskframe] [new-output-directory] | --record".into(),
        );
    }
    // Claim a fresh directory. A previous Learning stage is never overwritten.
    std::fs::create_dir(&output)?;

    let source = corpus.dataset().table().clone();
    let witnesses = taskframe.then(|| corpus.document_witnesses()).transpose()?;
    let plugin = Arc::new(DocumentSubsort {
        output: output.clone(),
    });
    let request = DatasetPluginRequest::new(
        plugin.plugin_id(),
        DatasetPluginOperation::Execute,
        DatasetConcept::new(
            DatasetRationalConcept::new(MODEL, vec!["is_dog".into(), "is_bird".into()], PLAN),
            DatasetEmpiricalConcept::new("corpus:animals", "language:dogs", "logic:subsort"),
        ),
        DatasetPluginValidationRequest::new(
            plugin.language_id(),
            WORKFLOW,
            DatasetPluginPayload::typed(corpus),
        ),
    )
    .with_input_artifact("primary")
    .with_output_artifact(OUTPUT);
    if let Some(witnesses) = witnesses {
        let mut dataset = gds::collections::dataset::core::DatasetOrb::named("animals", source);
        OculusHandle::new().register_plugin(&mut dataset, plugin)?;
        run_taskframe(witnesses, dataset, request)?;
        println!("Saved folder: {}", output.display());
        return Ok(());
    }
    let mediated = OculusHandle::new().mediate_dataframe("animals", source, plugin, &request)?;
    println!("Analytics receipt");
    for line in mediated.evaluation().mediation_trace() {
        println!("  {line}");
    }
    for (key, value) in &mediated.evaluation().response().report.facts {
        println!("  {key}: {value}");
    }
    println!("Saved folder: {}", output.display());
    println!(
        "Returned {} rows: {:?}",
        mediated.output().row_count(),
        mediated.output().column_names()
    );
    Ok(())
}

/// Use the Corpus's own Document → Source relation as the graph for this job.
fn run_taskframe(
    witnesses: std::collections::BTreeMap<String, String>,
    dataset: gds::collections::dataset::core::DatasetOrb,
    request: DatasetPluginRequest,
) -> Result<(), Box<dyn Error>> {
    use std::collections::{BTreeSet, HashMap};

    use gds::collections::dataframe::TableBuilder;
    use gds::collections::dataset::base_frame::graph_source::{
        GraphSources, LinkSource, NodeSource,
    };
    use gds::collections::dataset::core::bus::ConceptEnvelope;
    use gds::form::{
        ApplicationForm, Context, FormRequest, FormServer, FormShape, Morph, ProgramSpec, Shape,
        Specification,
    };
    use gds::shell::OculusPipeline;
    use gds::types::catalog::{GraphCatalog, InMemoryGraphCatalog};
    use gds::types::graph_store::GraphSnapshotIdentity;

    let docs: Vec<_> = witnesses.keys().cloned().collect();
    let sources: Vec<_> = witnesses.values().cloned().collect();
    let ids: BTreeSet<_> = docs.iter().chain(&sources).cloned().collect();
    let nodes = TableBuilder::new()
        .with_string_column("id", &ids.into_iter().collect::<Vec<_>>())
        .build()?;
    let links = TableBuilder::new()
        .with_string_column("id", &docs)
        .with_string_column("source", &docs)
        .with_string_column("target", &sources)
        .build()?;
    let projection = GraphSources::new(
        NodeSource::from_lazy(nodes.lazy())?,
        LinkSource::from_lazy(links.lazy())?,
    )
    .collect_graph_store(GraphSnapshotIdentity::new("animals", "lesson", 0))?;
    let catalog = Arc::new(InMemoryGraphCatalog::new());
    catalog.set("animals", projection.store());

    let program = ProgramSpec::new(
        FormShape::new(
            Shape::default(),
            Context::default(),
            Morph::new(vec!["shell.analytics.execute".into()]),
        ),
        Specification::new("animals.subsort".into(), None, HashMap::new()),
        vec![],
        vec![ApplicationForm::organon()],
        vec!["organon".into()],
    );
    let mut form = FormRequest::new(program, "documents-lesson");
    form.default_input = json!({"graphName": "animals"});
    form.op_inputs
        .insert("analytics.execute".into(), json!({"workflow": WORKFLOW}));
    let pipeline = OculusPipeline::new(dataset, [ConceptEnvelope::from_request(request)])?;
    let (print, returned) = FormServer::new().run_with_oculus(form, catalog, pipeline)?;
    let task = print.task_job_receipt.ok_or("no job")?;
    println!(
        "Job {} {}. Form satisfied: {}",
        task.job_id, task.state, print.ok
    );
    if !task.succeeded {
        return Err(format!("Analytics job failed: {:?}", task.error).into());
    }
    let [call] = task.pipeline_outputs.as_slice() else {
        return Err("expected one Analytics receipt".into());
    };
    println!("{}", serde_json::to_string_pretty(&call.rows)?);
    assert_eq!(call.rows["judgment"], "admitted");
    let dataset = returned.ok_or("no Dataset returned")?;
    let table = dataset
        .artifact(OUTPUT)
        .ok_or("missing Document judgments")?
        .table();
    assert_eq!(table.row_count(), docs.len());
    println!(
        "Returned {} rows: {:?}",
        table.row_count(),
        table.column_names()
    );
    Ok(())
}
