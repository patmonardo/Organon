//! Native Frame calls are independent. The caller chooses when to compose them.
use gds::collections::dataframe::col;
use gds::collections::dataset::{
    base_frame::{
        kg::KnowledgeGraph,
        source_provider::{CancellationToken, SourceArguments, SourceError, SourceValue},
        statement::Statement,
    },
    corpus::Corpus,
    dsl::functions::graph::{gql_arg, gql_col, matching, node, outgoing},
    logic_frame::LogicFrame,
    meta_frame::{MetaFrame, MetaFrameError},
    model::{ModelId, ModelKind, ModelSpec, ModelView},
    oculus::OculusHandle,
    plan::{EvalMode, Plan, PlanEnv},
    Dataset,
};
use gds::{gql_return, meta_frame, tbl_def};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn references() -> Result<Statement> {
    let nodes = tbl_def!((id: ["a", "b"]), (text: ["one", "four"]))?;
    let links = tbl_def!(
        (id: ["r"]), (source: ["a"]), (target: ["b"]), (kind: ["REFERENCES"]),
    )?;
    let graph = KnowledgeGraph::new(nodes, links)?;
    let query = matching(
        node("a"),
        [outgoing("r", node("b")).with_type("REFERENCES")],
    )
    .where_expr(gql_col("a", "id").eq(gql_arg("start")));
    let query = gql_return!(query; b.text as text);
    Ok(Statement::new(query, graph.sources()))
}

fn start(id: &str) -> SourceArguments {
    SourceArguments::from([("start".into(), SourceValue::String(id.into()))])
}

fn measurement_model() -> ModelSpec {
    ModelSpec {
        id: ModelId("measure".into()),
        kind: ModelKind::FeatureModel,
        input: ModelView::Tokens,
        output: ModelView::Features,
        description: None,
    }
}

fn measure(plan: Plan) -> Result<MetaFrame> {
    Ok(meta_frame! {
        model: measurement_model(),
        features: { "chars" => col("text").str().len_chars() },
        plan: plan,
    }?)
}

#[test]
fn gql_respects_bindings_and_cancellation_without_a_workflow() -> Result<()> {
    let eye = OculusHandle::new();
    let statement = references()?;
    let cancelled = CancellationToken::default();
    cancelled.cancel();
    assert!(matches!(
        eye.gql(&statement, Some(&start("a")), Some(&cancelled)),
        Err(SourceError::Cancelled)
    ));
    assert_eq!(eye.gql(&statement, Some(&start("b")), None)?.row_count(), 0);
    let base = eye.gql(&statement, Some(&start("a")), None)?;
    assert_eq!(base.row_count(), 1);
    assert!(base.path().collect()?.dataframe().equals(base.dataframe()));
    Ok(())
}

#[test]
fn sml_evaluates_a_bound_dataset_without_a_graph() -> Result<()> {
    let eye = OculusHandle::new();
    let frame = measure(Plan::from_var("notes"))?;
    assert!(matches!(
        eye.sml(&frame, &PlanEnv::new(), EvalMode::Fit),
        Err(MetaFrameError::Plan(_))
    ));
    let notes = Dataset::new(tbl_def!((text: ["one", "four"]))?);
    let env = PlanEnv::new()
        .bind_dataset("notes", notes)
        .with_preview_rows(1);
    let preview = eye.sml(&frame, &env, EvalMode::Preview)?;
    assert_eq!(preview.base().row_count(), 1);
    let fit = eye.sml(&frame, &env, EvalMode::Fit)?;
    assert_eq!(fit.base().row_count(), 2);
    assert!(fit.admission().is_admitted("chars"));
    assert_eq!(fit.history().len(), 1);
    Ok(())
}

#[test]
fn explicit_handoff_preserves_the_query_path() -> Result<()> {
    let eye = OculusHandle::new();
    let base = eye.gql(&references()?, Some(&start("a")), None)?;
    let frame = measure(Plan::from_base(base))?;
    let stage = eye.sml(&frame, &PlanEnv::new(), EvalMode::Fit)?;
    let result = stage.base();
    assert!(result.path().plan().kinds().contains(&"Join"));
    let replay = result.path().collect()?;
    assert!(replay.dataframe().equals(result.dataframe()));
    assert_eq!(
        replay
            .dataframe()
            .dataframe()
            .column("chars")?
            .u32()?
            .get(0),
        Some(4)
    );
    Ok(())
}

mod module_form {
    use super::*;
    use gds::collections::dataframe::lit;
    use gds::collections::dataset::{
        core::{taxonomy::Taxonomy, ConceptDriver, FrameFolder},
        corpus::{CorpusError, CorpusFrames, CorpusSpec},
        feature::{parse_featstruct, Feature},
        language::{Language, LanguageFrames, Structure, StructureError},
        model::MeaningSchema,
        plan::JudgmentInput,
    };

    fn form() -> MeaningSchema {
        MeaningSchema::new().atoms("text", ["noun", "verb"])
    }

    fn tag_form(verb_parent: &str) -> Result<MeaningSchema> {
        let hierarchy = Taxonomy::from_edges(
            [("noun", "tag"), ("verb", verb_parent), ("proper", "noun")]
                .map(|(a, b)| (a.to_owned(), b.to_owned())),
        )?;
        Ok(MeaningSchema::new()
            .with_taxonomy(hierarchy)
            .sort("text", "tag"))
    }

    #[test]
    fn token_properties_supply_the_marks_for_a_judgment_of_reflection() -> Result<()> {
        use gds::collections::dataset::{
            base_frame::gql_ir::OrderItem,
            core::table::Table,
            dsl::functions::graph::{gql_field, gql_id, gql_properties, gql_var},
            model::Model,
        };
        let tokens = Table::new("tokens")
            .text("id", ["t1", "t2", "t3"])
            .opt_text(
                "tag",
                vec![Some("proper".into()), Some("verb".into()), None],
            )
            .build()?;
        let links = tbl_def!((id: ["next"]), (source: ["t1"]), (target: ["t2"]))?;
        let graph = KnowledgeGraph::new(tokens, links)?;
        let query = gql_return!(matching(node("n"), []);
            token = gql_id("n"), tag = gql_field(gql_properties("n"), "tag"),
        )
        .order_by([OrderItem::asc(gql_var("token"))]);
        let eye = OculusHandle::new();
        let base = eye.gql(&Statement::new(query, graph.sources()), None, None)?;
        let form = tag_form("tag")?.sort("tag", "tag");
        let noun = Model::of_sort("noun", form.clone(), "tag", "noun")?;
        let frame = MetaFrame::build(
            ModelSpec::features("grammar"),
            None,
            vec![noun.as_feature("is_noun")?],
            Plan::from_base(base),
        )?
        .with_schema(form);
        let env = PlanEnv::new().with_preview_rows(1);
        let preview = eye.sml(&frame, &env, EvalMode::Preview)?;
        assert_eq!(preview.reflect_feature("is_noun")?.universal(), Some(true));

        let fit = eye.sml(&frame, &env, EvalMode::Fit)?;
        let rows = fit.reflect_feature("is_noun")?;
        assert_eq!(rows.singular(0)?, Some(true)); // proper is a subsort of noun
        assert_eq!(rows.singular(1)?, Some(false));
        assert_eq!(rows.singular(2)?, None); // no observed tag
        assert_eq!(rows.particular(), Some(true));
        assert_eq!(rows.universal(), Some(false));
        let result = fit.base();
        assert!(result
            .path()
            .collect()?
            .dataframe()
            .equals(result.dataframe()));
        Ok(())
    }

    fn classify(form: MeaningSchema, test: &'static str, mode: EvalMode) -> Result<LogicFrame> {
        let corpus = Corpus::from_texts(&["noun", "verb"])?.with_spec(CorpusSpec::new(
            "pos",
            "Parts of speech",
            "Nouns and verbs",
        ));
        let feature = JudgmentInput::optional(
            Feature::additive("is_noun", col("text").eq(lit(test))),
            parse_featstruct("[text='noun']").unwrap(),
        )
        .of_each_row();
        let meta = MetaFrame::build(
            ModelSpec::features("tags"),
            None,
            vec![feature],
            Plan::from_dataset(corpus.dataset().clone()).named("classify"),
        )?
        .with_schema(form);
        Ok(LogicFrame::open(corpus, meta, &PlanEnv::new(), mode)?)
    }

    #[test]
    fn a_saved_structure_returns_a_predicate_that_recognizes_an_unseen_subsort() -> Result<()> {
        let form = tag_form("tag")?;
        let frame = classify(form.clone(), "noun", EvalMode::Fit)?;
        let mut language = Language::new();
        let id = language.add_feature(frame.corpus(), frame.realized().unwrap(), "is_noun")?;
        assert!(language.modules().is_empty());
        let reopened = Language::from_frames(&language.frames()?)?;
        let structure = reopened.structure(&id).unwrap();
        assert_eq!(structure, &frame.structure_from_feature("is_noun")?);
        let values = &structure.feature_judgment().unwrap().values;
        assert_eq!(values["doc/0"].as_deref(), Some("true"));
        assert_eq!(values["doc/1"].as_deref(), Some("false"));

        let predicate = structure.as_feature(frame.corpus(), &form, "nominal")?;
        assert_eq!(predicate.featstruct.as_ref(), structure.featstruct());
        // Neither the old document positions nor a literal equality test
        // can yield the right answers for these three documents.
        let new = Corpus::from_texts(&["verb", "proper", "noun"])?;
        let stage = MetaFrame::build(
            ModelSpec::features("new-tags"),
            None,
            vec![predicate],
            Plan::from_dataset(new.dataset().clone()),
        )?
        .with_schema(form)
        .materialize(&PlanEnv::new(), EvalMode::Fit)?;
        let rows = stage.reflect_feature("nominal")?;
        assert_eq!(rows.singular(0)?, Some(false));
        assert_eq!(rows.singular(1)?, Some(true));
        assert_eq!(rows.singular(2)?, Some(true));
        Ok(())
    }

    #[test]
    fn an_unobserved_tag_stays_open_even_when_the_output_column_says_false() -> Result<()> {
        use gds::collections::dataset::core::table::Table;

        let mut corpus = Corpus::from_texts(&["noun", "verb"])?;
        let reordered = Table::new("tagged")
            .text("fileid", ["doc/1", "doc/0"])
            .text("text", ["verb", "noun"])
            .opt_text("tag", vec![None, Some("noun".into())])
            .build()?;
        *corpus.dataset_mut() = Dataset::new(reordered);
        let form = tag_form("tag")?.sort("tag", "tag");
        let proposal = JudgmentInput::optional(
            Feature::additive("is_noun", col("text").eq(lit("noun"))),
            parse_featstruct("[tag='noun']").unwrap(),
        )
        .of_each_row();
        let stage = MetaFrame::build(
            ModelSpec::features("tags"),
            None,
            vec![proposal],
            Plan::from_dataset(corpus.dataset().clone()),
        )?
        .with_schema(form.clone())
        .materialize(&PlanEnv::new(), EvalMode::Fit)?;
        let mut language = Language::new();
        let id = language.add_feature(&corpus, &stage, "is_noun")?;
        let reopened = Language::from_frames(&language.frames()?)?;
        let structure = reopened.structure(&id).unwrap();
        let values = &structure.feature_judgment().unwrap().values;
        assert_eq!(values["doc/0"].as_deref(), Some("true"));
        assert_eq!(values["doc/1"], None);
        structure.as_feature(&corpus, &form, "nominal")?;
        Ok(())
    }

    #[test]
    fn a_changed_witness_or_a_changed_judgment_breaks_the_return() -> Result<()> {
        let form = tag_form("tag")?;
        let frame = classify(form.clone(), "noun", EvalMode::Fit)?;
        let stage = frame.realized().unwrap();
        let structure = Structure::from_feature(frame.corpus(), stage, "is_noun")?;
        let edited = Corpus::from_texts(&["proper", "verb"])?;
        assert!(matches!(
            structure.as_feature(&edited, &form, "nominal"),
            Err(StructureError::DomainMismatch)
        ));
        assert!(matches!(
            structure.as_feature(frame.corpus(), &tag_form("noun")?, "nominal"),
            Err(StructureError::Disagreement(id)) if id == "doc/1"
        ));
        let mut changed = frame.corpus().clone();
        *changed.dataset_mut() = edited.dataset().clone();
        assert!(matches!(
            structure.as_feature(&changed, &form, "nominal"),
            Err(StructureError::Corpus(CorpusError::TextChanged(id))) if id == "doc/0"
        ));
        Ok(())
    }

    #[test]
    fn a_disputed_partial_or_mismatched_stage_cannot_add_a_structure() -> Result<()> {
        let mut language = Language::new();
        let disputed = classify(tag_form("tag")?, "verb", EvalMode::Fit)?;
        assert!(matches!(
            language.add_feature(disputed.corpus(), disputed.realized().unwrap(), "is_noun"),
            Err(StructureError::Reflection(_, reason)) if reason.contains("row 0")
        ));
        let preview = classify(tag_form("tag")?, "noun", EvalMode::Preview)?;
        assert!(matches!(
            language.add_feature(preview.corpus(), preview.realized().unwrap(), "is_noun"),
            Err(StructureError::IncompleteStage)
        ));
        let valid = classify(tag_form("tag")?, "noun", EvalMode::Fit)?;
        let stage = valid.realized().unwrap();
        let edited = Corpus::from_texts(&["proper", "verb"])?;
        assert!(matches!(
            language.add_feature(&edited, stage, "is_noun"),
            Err(StructureError::Corpus(CorpusError::TextChanged(id))) if id == "doc/0"
        ));
        let larger = Corpus::from_texts(&["noun", "verb", "proper"])?;
        assert!(matches!(
            language.add_feature(&larger, stage, "is_noun"),
            Err(StructureError::DomainMismatch)
        ));
        assert!(language.structures().is_empty());
        Ok(())
    }

    fn next_feature() -> Vec<JudgmentInput> {
        vec![JudgmentInput::optional(
            Feature::additive("nominal", col("is_noun").eq(lit(true))),
            parse_featstruct("[+is_noun]").unwrap(),
        )
        .of_each_row()]
    }

    #[test]
    fn a_module_licenses_the_next_featstruct_live_and_after_reopening() -> Result<()> {
        let mut frame = classify(form(), "noun", EvalMode::Fit)?;
        let structure = frame.structure_from_feature("is_noun")?;
        assert_eq!(
            structure.featstruct(),
            Some(&parse_featstruct("[text='noun']").unwrap())
        );
        let module = structure.module("nouns").unwrap();
        assert!(frame.form_from_module("nouns").is_err());
        assert!(frame.admit_modules(vec![module])?.is_empty());
        let returned = frame.form_from_module("nouns")?;
        assert_eq!(returned, form().flag("is_noun"));
        assert_eq!(frame.dyad().determination().schema(), Some(&form()));

        let spec = ModelSpec::features("phrases");
        let env = PlanEnv::new();
        let next = frame.then_from_module(
            "nouns",
            spec.clone(),
            next_feature(),
            |p| p,
            &env,
            EvalMode::Fit,
        )?;
        assert_eq!(next.lf_beginning(), frame.lf_end()?);
        assert!(next.realized().unwrap().history_is_continuous());
        let nominal = next.structure_from_feature("nominal")?;
        assert_eq!(
            nominal.feature_judgment().unwrap().values,
            structure.feature_judgment().unwrap().values
        );
        assert!(next.form_from_module("nouns").is_err());

        let dot = std::env::temp_dir().join(format!("module-form-{}", uuid::Uuid::new_v4()));
        FrameFolder::open(&dot)?.write_logic_frame(&frame)?;
        let folder = FrameFolder::open_existing(&dot)?;
        folder.verify()?;
        let saved = folder.resume_logic()?;
        assert_eq!(saved.form_from_module("nouns")?, returned);
        let mut second =
            saved.then_from_module("nouns", spec, next_feature(), |p| p, &env, EvalMode::Fit)?;
        assert_eq!(second.structure_from_feature("nominal")?, nominal);
        assert_eq!(second.lf_end()?, next.lf_end()?);
        let module = nominal.module("nominals").unwrap();
        assert!(second.admit_modules(vec![module])?.is_empty());
        assert_eq!(
            second.form_from_module("nominals")?,
            returned.clone().flag("nominal")
        );
        folder.write_logic_frame(&second)?;
        folder.verify()?;
        assert_eq!(folder.read_model(1)?.schema, Some(returned));
        assert_eq!(
            folder.resume_logic()?.form_from_module("nominals")?,
            second.form_from_module("nominals")?
        );
        std::fs::remove_dir_all(dot)?;
        Ok(())
    }

    #[test]
    fn one_saved_structure_supports_full_and_partial_modules_and_a_new_projection() -> Result<()> {
        let mut frame = classify(form(), "noun", EvalMode::Fit)?;
        let source = frame.structure_from_feature("is_noun")?;
        let id = source.id();
        let mut language = Language::from_modules(vec![
            source.module("full").unwrap(),
            source.module_where("first", |doc| doc == "doc/0").unwrap(),
        ]);
        let mark = Structure::new(parse_featstruct("[text='verb']").unwrap());
        let unused = language.add_structure(mark.clone());
        assert!(frame.admit_language(language)?.is_empty());
        let tables = frame.language().frames()?;
        assert_eq!(tables.rows("language", "structures")?.len(), 2);
        assert_eq!(tables.rows("language", "structure_values")?.len(), 2);
        assert_eq!(tables.rows("language", "module_structures")?.len(), 2);
        let query = gql_return!(matching(node("m").with_label("LanguageModule"), [
            outgoing("r", node("s").with_label("Structure")).with_type("DERIVED_FROM"),
        ]); m.name as module, s.fingerprint as origin);
        assert_eq!(
            tables
                .query::<LanguageFrames>("modules", query, None)?
                .row_count(),
            2
        );
        assert_eq!(
            tables.rows("language", "modules")?.opt_text("judgment")?,
            [None, None]
        );

        let dot = std::env::temp_dir().join(format!("structure-{}", uuid::Uuid::new_v4()));
        FrameFolder::open(&dot)?.write_logic_frame(&frame)?;
        let folder = FrameFolder::open_existing(&dot)?;
        folder.verify()?;
        let saved = folder.resume_logic()?;
        let restored = &saved.lf.language;
        let declaration = &saved.resumed.restored().plan_spec;
        assert_eq!(declaration.name.as_deref(), Some("classify"));
        let rebuilt = saved
            .resumed
            .restored()
            .build(Corpus::from_texts(&["noun", "verb"])?.dataset().clone())?;
        assert_eq!(&rebuilt.plan().spec(), declaration);
        assert_eq!(saved.lf.corpus.spec(), frame.corpus().spec());
        assert_eq!(saved.lf.corpus.spec().id, "pos");
        assert_eq!(restored.structure(&unused), Some(&mark));
        let whole = restored.structure(&id).unwrap();
        assert_eq!(whole, &source);
        for module in restored.modules() {
            assert_eq!(module.structure(), Some(whole));
        }
        assert_eq!(
            restored.modules()[1]
                .feature_judgment()
                .unwrap()
                .values
                .len(),
            1
        );
        let second = whole.module_where("second", |doc| doc == "doc/1").unwrap();
        assert_eq!(
            second.feature_judgment().unwrap().values["doc/1"].as_deref(),
            Some("false")
        );
        assert!(saved.form_from_module("first").is_err());
        let mut next = saved.then_from_module(
            "full",
            ModelSpec::features("phrases"),
            next_feature(),
            |p| p,
            &PlanEnv::new(),
            EvalMode::Fit,
        )?;
        next.admit_modules(vec![second])?;
        assert_eq!(next.language().structure(&unused), Some(&mark));
        assert_eq!(next.corpus().spec(), saved.lf.corpus.spec());
        assert_eq!(next.lf_beginning(), frame.lf_end()?);
        std::fs::remove_dir_all(dot)?;
        Ok(())
    }

    #[test]
    fn persistence_refuses_changed_witnesses_or_broken_structure_links() -> Result<()> {
        let frame = classify(form(), "noun", EvalMode::Fit)?;
        let source = frame.structure_from_feature("is_noun")?;
        let subset = source.module_where("first", |doc| doc == "doc/0").unwrap();
        let language = Language::from_modules(vec![subset]);
        let tables = language.frames()?;
        assert_eq!(
            LanguageFrames::from_frames(&tables)?.structure(&source.id()),
            Some(&source)
        );
        for (name, column) in [
            ("structure_values", "witness"),
            ("module_structures", "structure_id"),
        ] {
            let changed = tables
                .get(name)
                .unwrap()
                .with_columns(&[lit("changed").alias(column)])?;
            assert!(LanguageFrames::from_frames(&tables.clone().with(name, changed)).is_err());
        }
        let bad = frame
            .corpus()
            .clone()
            .with_spec(CorpusSpec::new("", "Parts of speech", "All"));
        assert!(CorpusFrames::new(bad, vec![]).frames().is_err());
        Ok(())
    }

    #[test]
    fn corpus_scope_and_unprojected_structures_contribute_to_frame_identity() -> Result<()> {
        let open = |scope: &str| -> Result<LogicFrame> {
            let corpus = Corpus::from_texts(&["noun", "verb"])?.with_spec(CorpusSpec::new(
                "pos",
                "Parts of speech",
                scope,
            ));
            let meta = measure(Plan::from_dataset(corpus.dataset().clone()))?;
            Ok(LogicFrame::open(
                corpus,
                meta,
                &PlanEnv::new(),
                EvalMode::Fit,
            )?)
        };
        let mut first = open("Tokens")?;
        let other = open("Sentences")?;
        assert_eq!(
            first.corpus().document_witnesses()?,
            other.corpus().document_witnesses()?
        );
        assert_ne!(first.lf_beginning(), other.lf_beginning());
        assert_ne!(first.lf_end()?, other.lf_end()?);
        let original = first.lf_end()?;
        let mut language = Language::new();
        let source = first.structure_from_feature("chars")?;
        let id = language.add_structure(source.clone());
        first.admit_language(language)?;
        assert_ne!(first.lf_end()?, original);
        let restored = LanguageFrames::from_frames(&first.language().frames()?)?;
        assert!(restored.modules().is_empty());
        assert_eq!(restored.structure(&id), Some(&source));
        Ok(())
    }

    #[test]
    fn a_plan_spec_can_bind_a_new_source_but_cannot_skip_raw_steps() {
        use gds::collections::dataset::plan::PlanSource;
        let plan = Plan::from_var("first")
            .named("classify")
            .select_where("is_noun")
            .project(["text"])
            .infer_subsort("is_noun", "word", "is_word");
        let spec = plan.spec();
        let rebound = spec.bind(PlanSource::var("second")).unwrap();
        assert_eq!(rebound.spec(), spec);
        assert!(matches!(rebound.source(), PlanSource::Var(name) if name == "second"));
        let raw = plan.filter(lit(true)).spec();
        assert_eq!(raw.bind(PlanSource::var("second")).unwrap_err(), ["filter"]);
    }

    #[test]
    fn equal_counts_with_the_wrong_documents_cannot_extend_a_form() -> Result<()> {
        let mut frame = classify(form(), "verb", EvalMode::Fit)?;
        let module = frame
            .structure_from_feature("is_noun")?
            .module("nouns")
            .unwrap();
        assert!(frame.admit_modules(vec![module])?.is_empty());
        let reason = frame.form_from_module("nouns").unwrap_err().to_string();
        assert!(
            reason.contains("disagrees") && reason.contains("doc/0"),
            "{reason}"
        );
        Ok(())
    }

    #[test]
    fn partial_or_incompatible_judgments_cannot_redefine_a_form() -> Result<()> {
        let mut frame = classify(form(), "noun", EvalMode::Fit)?;
        let structure = frame.structure_from_feature("is_noun")?;
        let subset = structure
            .module_where("subset", |id| id == "doc/0")
            .unwrap();
        assert!(frame.admit_modules(vec![subset])?.is_empty());
        assert!(frame
            .form_from_module("subset")
            .unwrap_err()
            .to_string()
            .contains("complete"));
        let mut preview = classify(form(), "noun", EvalMode::Preview)?;
        let module = structure.module("nouns").unwrap();
        preview.admit_modules(vec![module.clone()])?;
        assert!(preview
            .form_from_module("nouns")
            .unwrap_err()
            .to_string()
            .contains("Fit"));
        let mut conflict = classify(form().number("is_noun"), "noun", EvalMode::Fit)?;
        assert!(conflict.admit_modules(vec![module])?.is_empty());
        let reason = conflict.form_from_module("nouns").unwrap_err().to_string();
        assert!(reason.contains("incompatible"), "{reason}");
        Ok(())
    }
}

#[test]
fn gql_can_inspect_a_logic_frame_without_advancing_it() -> Result<()> {
    let corpus = Corpus::from_texts(&["one", "four"])?;
    let meta = measure(Plan::from_dataset(corpus.dataset().clone()))?;
    let logic = LogicFrame::open(corpus, meta, &PlanEnv::new(), EvalMode::Fit)?;
    let end = logic.lf_end()?;

    // Ask which BaseFrame supplied this LogicFrame's appearance.
    let query = gql_return!(matching(node("f").with_label("LogicFrame"), [
        outgoing("d", node("pair")).with_type("HAS_DYAD"),
        outgoing("b", node("base")).with_type("HAS_BASE_FRAME"),
    ]); base.end as fingerprint);
    let statement = Statement::new(query, logic.stage_sources()?);
    let answer = OculusHandle::new().gql(&statement, None, None)?;
    let fingerprints = answer
        .dataframe()
        .dataframe()
        .column("fingerprint")?
        .str()?;
    assert_eq!(fingerprints.len(), 1);
    let expected = logic.dyad().appearance().fingerprint();
    assert_eq!(fingerprints.get(0), Some(expected.as_str()));
    assert_eq!(logic.lf_end()?, end);
    assert_eq!(logic.history().len(), 1);
    Ok(())
}

mod shell {
    use super::*;
    use gds::collections::dataset::{
        core::FrameObject, language::Language, logic_frame::LogicFrameError,
    };
    use gds::collections::graphframe::{GraphFrame, GraphProcedureExpr};
    use gds::form::{
        ApplicationForm, Context, FormRequest, FormServer, FormShape, Morph, ProgramSpec, Shape,
        Specification,
    };
    use gds::projection::eval::algorithm::ExecutionMode;
    use gds::shell::{FrameAnalysis, OculusPipeline, ShellEvaluator, ShellPlan};
    use gds::types::{
        catalog::{GraphCatalog, InMemoryGraphCatalog},
        graph_store::{DefaultGraphStore, GraphStore},
        random::{RandomGraphConfig, RandomRelationshipConfig},
    };
    use serde_json::json;
    use std::sync::Arc;

    fn store() -> Arc<DefaultGraphStore> {
        Arc::new(
            DefaultGraphStore::random(&RandomGraphConfig {
                seed: Some(11),
                node_count: 32,
                relationships: vec![RandomRelationshipConfig::new("LINK", 0.5)],
                ..RandomGraphConfig::default()
            })
            .unwrap(),
        )
    }

    fn form(steps: &[(&str, &str)]) -> FormRequest {
        let program = ProgramSpec::new(
            FormShape::new(
                Shape::default(),
                Context::default(),
                Morph::new(
                    steps
                        .iter()
                        .map(|(op, _)| format!("shell.analytics.{op}"))
                        .collect(),
                ),
            ),
            Specification::new("frame.analysis".into(), None, Default::default()),
            vec![],
            vec![ApplicationForm::organon()],
            vec!["organon".into()],
        );
        let mut request = FormRequest::new(program, "reader");
        request.default_input = json!({"graphName":"notes"});
        for (op, id) in steps {
            request
                .op_inputs
                .insert(format!("analytics.{op}"), json!({"analysis":id}));
        }
        request
    }

    fn sml(plan: Plan) -> Result<FrameAnalysis> {
        Ok(FrameAnalysis::Sml {
            frame: Arc::new(measure(plan)?),
            env: PlanEnv::new(),
            mode: EvalMode::Fit,
        })
    }

    #[test]
    fn form_measures_the_full_gql_artifact_and_returns_only_a_sample() -> Result<()> {
        let catalog = Arc::new(InMemoryGraphCatalog::new());
        catalog.set("notes", store());
        let server = FormServer::new();
        for (unit, admitted, reason) in [
            ("both", "chars", "contradicts-essence"),
            ("bytes", "bytes", "inappropriate"),
        ] {
            let mut request = form(&[("sml", ""), ("gql", "")]);
            request.op_inputs.insert(
                "analytics.gql".into(),
                json!({"query":"MATCH (a)-[e]->(b) RETURN e.kind"}),
            );
            request.op_inputs.insert(
                "analytics.sml".into(),
                json!({"model":{"kind":"measure","unit":unit}}),
            );
            let app = server.prepare(request, catalog.clone())?;
            assert_eq!(
                app.graph_intent()
                    .unwrap()
                    .pipeline_graph()
                    .execution_order(),
                &[1, 0]
            );
            let (print, world) = app.run_with_dataset()?;
            let job = print.task_job_receipt.unwrap();
            assert!(job.succeeded, "{:?}", job.error);
            let stage = &job.pipeline_outputs[0].rows;
            let projection = &job.pipeline_outputs[1].rows["result"];
            assert_eq!(stage["rowCount"], projection["rowCount"]);
            assert_eq!(stage["result"]["truncated"], true);
            assert_eq!(stage["result"]["admitted"], json!([admitted]));
            assert_eq!(stage["result"]["refusals"][0]["reason"], reason);
            assert_eq!(stage["result"]["columns"][0]["values"], json!(vec![4; 100]));
            let world = world.unwrap();
            let Some(FrameObject::Meta(meta)) =
                world.artifact("metaframe.sml.stage").unwrap().frame()
            else {
                panic!()
            };
            assert!(meta.base().row_count() > 100);
            assert!(meta.base().path().plan().kinds().contains(&"Join"));
        }
        Ok(())
    }

    #[test]
    fn form_reproduces_doctrine_feature_judgments_without_gql() -> Result<()> {
        let recorded: serde_json::Value = serde_json::from_str(include_str!(
            "../fixtures.old/collections/dataset/metaframe/dataset_mf_feature_dag.json"
        ))?;
        let catalog = Arc::new(InMemoryGraphCatalog::new());
        catalog.set("notes", store());
        let server = FormServer::new();
        for case in recorded["cases"].as_array().unwrap() {
            let mut request = form(&[("sml", "")]);
            request
                .op_inputs
                .insert("analytics.sml".into(), json!({"model": case["proposal"]}));
            let (print, _) = server
                .prepare(request, catalog.clone())?
                .run_with_dataset()?;
            let job = print.task_job_receipt.unwrap();
            assert!(job.succeeded, "{:?}", job.error);
            let stage = &job.pipeline_outputs[0].rows;
            assert!(stage["input"].is_null());
            assert_eq!(stage["result"]["order"], recorded["order"]);
            assert_eq!(stage["result"]["links"], recorded["links"]);
            for key in ["columns", "admitted", "refusals"] {
                assert_eq!(stage["result"][key], case[key]);
            }
        }
        Ok(())
    }

    #[test]
    fn query_the_fitted_stage_even_when_the_reader_was_refused() -> Result<()> {
        let catalog = Arc::new(InMemoryGraphCatalog::new());
        catalog.set("notes", store());
        let server = FormServer::new();
        let mut model: serde_json::Value =
            serde_json::from_str(include_str!("../Doctrine/DATASET/model.json"))?;
        let mut request = form(&[("gql", ""), ("sml", "")]);
        let queries = [
            "MATCH (a:Feature)-[:DEPENDS_ON]->(b:Feature)-[:DEPENDS_ON]->(c:Feature) RETURN a.name, b.name, c.name, a.status, b.status, c.status",
            "MATCH (a:Plan)-[r:CONSIDERS]->(b:Feature) WHERE b.status <> 'admitted' RETURN b.name, b.status, b.ground, r.kind",
            "MATCH (a:Feature) WHERE a.name = 'notes' RETURN a.name, a.ground",
            "MATCH (a:Feature) WHERE a.name = 'isn''t here' RETURN a.name",
        ];
        for (i, query) in queries.iter().enumerate() {
            model["features"][1]["provides"] = json!("Quantity");
            request
                .op_inputs
                .insert("analytics.sml".into(), json!({"model":model}));
            request.op_inputs.insert(
                "analytics.gql".into(),
                json!({"source":"metaframe.sml.stage","query":query}),
            );
            let app = server.prepare(request.clone(), catalog.clone())?;
            let graph = app.graph_intent().unwrap().pipeline_graph();
            assert_eq!(graph.execution_order(), &[1, 0]);
            assert!(graph.model_review().unwrap()["graph"]["links"]
                .as_array()
                .unwrap()
                .contains(&json!(["Feature", "DEPENDS_ON", "Feature"])));
            let (print, world) = app.run_with_dataset()?;
            let job = print.task_job_receipt.unwrap();
            assert!(job.succeeded, "{:?}", job.error);
            let result = &job.pipeline_outputs[0].rows["result"];
            assert_eq!(result["source"], "metaframe.sml.stage");
            let columns = &result["columns"];
            match i {
                0 => {
                    for (j, value) in [
                        "total",
                        "references",
                        "citations",
                        "depends-on-refused",
                        "ill-typed-dependency",
                        "admitted",
                    ]
                    .iter()
                    .enumerate()
                    {
                        assert_eq!(columns[j]["values"], json!([value]));
                    }
                }
                1 => {
                    assert_eq!(result["rowCount"], 2);
                    assert_eq!(columns[3]["values"], json!(["CONSIDERS", "CONSIDERS"]));
                    assert!(columns[2]["values"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .all(|v| v.as_str().unwrap().contains("Quantity")));
                }
                2 => assert_eq!(columns[1]["values"], json!([null])),
                _ => assert_eq!(result["rowCount"], 0),
            }
            let world = world.unwrap();
            assert!(matches!(
                world.artifact("metaframe.sml.stage").unwrap().frame(),
                Some(FrameObject::Meta(_))
            ));
            assert!(matches!(
                world.artifact("baseframe.gql.matches").unwrap().frame(),
                Some(FrameObject::Base(_))
            ));
        }
        Ok(())
    }

    #[test]
    fn the_type_of_an_edge_is_distinct_from_admission_at_either_end() -> Result<()> {
        let catalog = Arc::new(InMemoryGraphCatalog::new());
        catalog.set("notes", store());
        let server = FormServer::new();
        let mut model: serde_json::Value =
            serde_json::from_str(include_str!("../Doctrine/DATASET/model.json"))?;
        let inspect = |model: &serde_json::Value, query: &str| -> Result<serde_json::Value> {
            let mut request = form(&[("sml", ""), ("gql", "")]);
            request
                .op_inputs
                .insert("analytics.sml".into(), json!({"model":model}));
            request.op_inputs.insert(
                "analytics.gql".into(),
                json!({"source":"metaframe.sml.stage", "query":query}),
            );
            let app = server.prepare(request, catalog.clone())?;
            let (print, _) = app.run_with_dataset()?;
            let job = print.task_job_receipt.unwrap();
            assert!(job.succeeded, "{:?}", job.error);
            Ok(job.pipeline_outputs[1].rows["result"]["columns"].clone())
        };
        let query = "MATCH (a:Feature)-[r:DEPENDS_ON]->(b:Feature) WHERE r.column = 'citations' RETURN r.requires, r.provides, r.typing, a.status";
        let ok = inspect(&model, query)?;
        assert_eq!(ok[0]["values"], json!(["Count"]));
        assert_eq!(ok[1]["values"], json!(["CitationCount"]));
        assert_eq!(ok[2]["values"], json!(["well-typed"]));
        assert_eq!(ok[3]["values"], json!(["admitted"]));

        model["features"][1]["provides"] = json!("Quantity");
        let bad = inspect(&model, query)?;
        assert_eq!(bad[1]["values"], json!(["Quantity"]));
        assert_eq!(bad[2]["values"], json!(["ill-typed"]));
        assert_eq!(bad[3]["values"], json!(["ill-typed-dependency"]));
        let upstream = inspect(&model, "MATCH (a:Feature)-[r:DEPENDS_ON]->(b:Feature) WHERE r.column = 'references' RETURN r.typing, a.status, b.status")?;
        assert_eq!(upstream[0]["values"], json!(["well-typed"]));
        assert_eq!(upstream[1]["values"], json!(["depends-on-refused"]));
        assert_eq!(upstream[2]["values"], json!(["ill-typed-dependency"]));

        model["features"][1]
            .as_object_mut()
            .unwrap()
            .remove("provides");
        let silent = inspect(&model, query)?;
        assert_eq!(silent[0]["values"], json!(["Count"]));
        assert_eq!(silent[1]["values"], json!([null]));
        assert_eq!(silent[2]["values"], json!(["untyped"]));
        assert_eq!(silent[3]["values"], json!(["admitted"]));

        model["features"] = json!([{"name":"independent","left":"value","unit":"count","right":1}]);
        let empty = inspect(&model, query)?;
        assert_eq!(empty[0]["values"], json!([]));
        Ok(())
    }

    #[test]
    fn preview_refuses_invalid_stage_patterns_missing_inputs_and_reciprocal_cycles() {
        let catalog = Arc::new(InMemoryGraphCatalog::new());
        catalog.set("notes", store());
        let server = FormServer::new();
        let model: serde_json::Value =
            serde_json::from_str(include_str!("../Doctrine/DATASET/model.json")).unwrap();
        let mut request = form(&[("sml", ""), ("gql", "")]);
        let query = |text: &str| json!({"source":"metaframe.sml.stage","query":text});
        let valid = query("MATCH (a:Feature) RETURN a.name");
        let mut missing = form(&[("gql", "")]);
        missing
            .op_inputs
            .insert("analytics.gql".into(), valid.clone());
        assert!(server.prepare(missing, catalog.clone()).is_err());
        request
            .op_inputs
            .insert("analytics.sml".into(), json!({"model":model}));
        for invalid in [
            query("MATCH (x:Feature) RETURN x.missing"),
            query("MATCH (p:Plan)-[r:CONSIDERS]->(x:Feature) RETURN r.typing"),
            query("MATCH (x:Feature) RETURN x.name, x.name"),
            query("MATCH (x:Feature) WHERE y.name = 'notes' RETURN x.name"),
            query("MATCH (x:Feature) RETURN x.name DELETE x"),
            query("MATCH (x:Feature)-[:PROVIDES]->(y) RETURN x.name"),
            query("MATCH (x)-->(a)-->(b)-->(c)-->(d) RETURN x.name"),
            json!({"source":"another-job","query":"MATCH (a) RETURN a.id"}),
        ] {
            request
                .op_inputs
                .insert("analytics.gql".into(), invalid.clone());
            assert!(
                server.prepare(request.clone(), catalog.clone()).is_err(),
                "{invalid}"
            );
        }
        request.op_inputs.insert(
            "analytics.sml".into(),
            json!({"model":{"kind":"measure","unit":"both"}}),
        );
        request.op_inputs.insert("analytics.gql".into(), valid);
        assert!(server.prepare(request, catalog).is_err());
    }

    #[test]
    fn factorial_preview_precedes_fit_and_gql_can_inspect_the_final_trial() -> Result<()> {
        let catalog = Arc::new(InMemoryGraphCatalog::new());
        catalog.set("notes", store());
        let mut study: serde_json::Value =
            serde_json::from_str(include_str!("../Doctrine/DATASET/recognition.json"))?;
        for n in [4, 8, 2] {
            if n == 8 {
                study["rules"]["trim"] = json!("vary");
                study["tokens"][0]["spelling"] = json!(" Apple. ");
            }
            if n == 2 {
                study["rules"] = json!({"lowercase":"on","strip_period":"on","trim":"vary"});
                study["test"] = json!("trim");
            }
            let mut request = form(&[("sml", ""), ("gql", "")]);
            request.op_inputs.insert(
                "analytics.sml".into(),
                json!({"model":{"kind":"recognition","study":study}}),
            );
            request.op_inputs.insert("analytics.gql".into(),json!({"source":"metaframe.sml.stage","query":"MATCH (a:Feature) WHERE a.name = 'correct' RETURN a.status"}));
            let server = FormServer::new();
            let app = server.prepare(request, catalog.clone())?;
            let review = &app
                .graph_intent()
                .unwrap()
                .pipeline_graph()
                .model_review()
                .unwrap()["experiment"];
            assert_eq!(review["study"], study);
            assert_eq!(review["trials"].as_array().unwrap().len(), n);
            assert!(review.get("observations").is_none());
            let (print, _) = app.run_with_dataset()?;
            let job = print.task_job_receipt.unwrap();
            assert!(job.succeeded, "{:?}", job.error);
            let e = &job.pipeline_outputs[0].rows["experiment"];
            assert_eq!(e["verdict"], "Refuted");
            assert_eq!(e["observations"][n - 1][0]["candidate"], "apple");
            assert_eq!(e["effects"].as_array().unwrap().len(), n - 1);
            assert_eq!(e["comparisons"].as_array().unwrap().len(), 3 * n / 2);
            if n == 4 {
                assert_eq!(e["effects"][0]["estimate"], 0.0);
                assert_eq!(e["comparisons"][0]["token"], "company");
                assert_eq!(e["comparisons"][0]["changed"], true);
            }
            assert_eq!(
                job.pipeline_outputs[1].rows["result"]["columns"][0]["values"],
                json!(["admitted"])
            );
        }
        Ok(())
    }

    #[test]
    fn recognition_refuses_invalid_units_and_fixed_hypotheses_at_preview() -> Result<()> {
        let catalog = Arc::new(InMemoryGraphCatalog::new());
        catalog.set("notes", store());
        let study: serde_json::Value =
            serde_json::from_str(include_str!("../Doctrine/DATASET/recognition.json"))?;
        for (field, value) in [
            ("test", json!("trim")),
            ("tokens", json!([study["tokens"][0], study["tokens"][0]])),
            ("expression", json!("extra")),
        ] {
            let mut invalid = study.clone();
            invalid[field] = value;
            let mut request = form(&[("sml", "")]);
            request.op_inputs.insert(
                "analytics.sml".into(),
                json!({"model":{"kind":"recognition","study":invalid}}),
            );
            assert!(FormServer::new().prepare(request, catalog.clone()).is_err());
        }
        Ok(())
    }

    #[test]
    fn preview_types_the_model_and_fit_decides_which_columns_appear() -> Result<()> {
        let mut model: serde_json::Value =
            serde_json::from_str(include_str!("../Doctrine/DATASET/model.json"))?;
        let catalog = Arc::new(InMemoryGraphCatalog::new());
        catalog.set("notes", store());
        let server = FormServer::new();
        let fit = |model: &serde_json::Value| -> Result<_> {
            let mut request = form(&[("sml", "")]);
            request
                .op_inputs
                .insert("analytics.sml".into(), json!({"model":model}));
            let app = server.prepare(request, catalog.clone())?;
            let review = app
                .graph_intent()
                .unwrap()
                .pipeline_graph()
                .model_review()
                .unwrap()
                .clone();
            let (print, _) = app.run_with_dataset()?;
            let job = print.task_job_receipt.unwrap();
            assert!(job.succeeded, "{:?}", job.error);
            let result = job.pipeline_outputs[0].rows["result"].clone();
            assert_eq!(review["order"], result["order"]);
            Ok((review, result))
        };
        let (review, result) = fit(&model)?;
        assert_eq!(review["features"][0]["name"], "references");
        assert_eq!(
            review["features"][1]["downstream"],
            json!(["references", "total"])
        );
        assert_eq!(review["order"][0], "citations");
        assert_eq!(review["links"][0]["typing"]["status"], "well-typed");
        assert!(review["revision"].is_null());
        assert_eq!(
            result["columns"][4],
            json!({"name":"total","values":[8,10,12]})
        );

        model["previousSchema"] = model["schema"].clone();
        model["features"][1]["provides"] = json!("Quantity");
        let (review, result) = fit(&model)?;
        assert_eq!(review["revision"]["compatibility"], "identical");
        assert_eq!(
            review["links"][0]["typing"],
            json!({
                "status":"ill-typed", "provides":"Quantity", "requires":"Count"
            })
        );
        assert_eq!(result["admitted"], json!(["citations", "notes"]));
        assert_eq!(result["refusals"][0]["reason"], "ill-typed-dependency");
        assert_eq!(result["refusals"][1]["reason"], "depends-on-refused");

        model["features"][1]["unit"] = json!("seconds");
        model["schema"]["units"] = json!(["count"]);
        let (review, result) = fit(&model)?;
        assert_eq!(review["revision"]["compatibility"], "breaking");
        assert_eq!(
            review["revision"]["newlyInappropriate"],
            json!(["citations"])
        );
        assert_eq!(result["admitted"], json!(["notes"]));
        assert_eq!(result["refusals"][1]["reason"], "inappropriate");

        // Relicensing a mark releases it for judgment, but it can still
        // contradict the count seed. Revision alone never admits a Feature.
        model["previousSchema"] = model["schema"].clone();
        model["schema"]["units"] = json!(["count", "seconds"]);
        let (review, result) = fit(&model)?;
        assert_eq!(review["revision"]["newlyAppropriate"], json!(["citations"]));
        assert_eq!(result["admitted"], json!(["notes"]));
        assert_eq!(result["refusals"][1]["reason"], "contradicts-essence");
        Ok(())
    }

    #[test]
    fn model_preview_rejects_missing_inputs_cycles_and_unrecognized_settings() {
        let catalog = Arc::new(InMemoryGraphCatalog::new());
        catalog.set("notes", store());
        let server = FormServer::new();
        for config in [
            json!({"model":{"kind":"measure","unit":"bytes"}}),
            json!({"model":{"kind":"features","values":[1],"features":[
                {"name":"a","left":"b","right":1,"unit":"count"},
                {"name":"b","left":"a","right":1,"unit":"count"}
            ]}}),
            json!({"model":{"kind":"features","values":[1],"features":[
                {"name":"a","left":"value","right":1,"unit":"count","expr":"ignored"}
            ]}}),
            json!({"model":{"kind":"features","values":[],"features":[]}}),
            json!({"model":{"kind":"features","values":[1],"features":[
                {"name":"a","left":"absent","right":1,"unit":"count"}
            ]}}),
            json!({"model":{"kind":"features","values":[1],"features":[
                {"name":"a","left":"value","right":1,"unit":"count","provides":"Count"}
            ]}}),
            json!({"model":{"kind":"features","schema":{"units":["count"],"sorts":["K","K"]},
                "values":[1],"features":[{"name":"a","left":"value","right":1,"unit":"count"}]}}),
            json!({"model":{"kind":"features","schema":{"units":["seconds"]},
                "values":[1],"features":[{"name":"a","left":"value","right":1,"unit":"seconds"}]}}),
        ] {
            let mut request = form(&[("sml", "")]);
            request
                .op_inputs
                .insert("analytics.sml".into(), config.clone());
            assert!(
                server.prepare(request, catalog.clone()).is_err(),
                "{config}"
            );
        }
    }

    #[test]
    fn taskd_composes_named_frames_and_keeps_each_runs_objects_local() -> Result<()> {
        let corpus = Corpus::from_texts(&["four"])?;
        let nodes = tbl_def!((id: ["list", "doc/0"]), (text: ["list", "four"]))?;
        let links =
            tbl_def!((id: ["r"]), (source: ["list"]), (target: ["doc/0"]), (kind: ["REFERENCES"]))?;
        let graph = KnowledgeGraph::new(nodes, links)?;
        let q = matching(
            node("a"),
            [outgoing("r", node("b")).with_type("REFERENCES")],
        )
        .where_expr(gql_col("a", "id").eq(gql_arg("start")));
        let statement = Statement::new(
            gql_return!(q; b.id as fileid, b.text as text),
            graph.sources(),
        );
        // Ask Logic to judge a consumer with an unsatisfied prerequisite.
        use gds::collections::dataset::language::{
            CorpusSelection, LanguageModule, ModuleKind, ModuleProvenance, Port,
        };
        let consumer = LanguageModule::opaque(
            "reader",
            ModuleKind::Parser,
            "reader-v1",
            ModuleProvenance::new(CorpusSelection::default(), "authored", "needs a tagger"),
        )
        .requiring(Port::new("pos", "word"));
        let inspect =
            gql_return!(matching(node("m").with_label("ModuleJudgment"), []); m.status as status);
        let inputs = OculusPipeline::new(corpus.dataset().clone(), [])?
            .with_analysis(
                "selected",
                FrameAnalysis::Gql {
                    statement,
                    args: Some(start("list")),
                },
            )?
            .with_analysis("measured", sml(Plan::from_var("selected"))?)?
            .with_analysis(
                "judged",
                FrameAnalysis::Hol {
                    stage: "measured".into(),
                    corpus: Arc::new(corpus),
                    language: Language::from_modules(vec![consumer]),
                },
            )?
            .with_analysis(
                "evidence",
                FrameAnalysis::Inspect {
                    logic: "judged".into(),
                    query: inspect,
                    args: None,
                },
            )?;
        // Deliberately author consumers first. The dependency graph orders execution.
        let request = form(&[
            ("inspect", "evidence"),
            ("hol", "judged"),
            ("sml", "measured"),
            ("gql", "selected"),
        ]);
        let catalog = Arc::new(InMemoryGraphCatalog::new());
        catalog.set("notes", store());
        let server = FormServer::new();
        for _ in 0..2 {
            let app =
                server.prepare_with_oculus(request.clone(), catalog.clone(), inputs.clone())?;
            let plan = app.graph_intent().unwrap().pipeline_graph();
            assert_eq!(plan.execution_order(), &[3, 2, 1, 0]);
            let (print, world) = app.run_with_dataset()?;
            let job = print.task_job_receipt.unwrap();
            assert!(job.succeeded, "{:?}", job.error);
            assert_eq!(job.pipeline_outputs[0].rows["analysis"], "evidence");
            assert_eq!(job.pipeline_outputs[1].component, "analytics.hol");
            assert_eq!(job.pipeline_outputs[1].rows["frame"], "LogicFrame");
            let world = world.unwrap();
            let get = |id| world.artifact(id).unwrap().frame().unwrap();
            let FrameObject::Base(selected) = get("selected") else {
                panic!()
            };
            assert_eq!(selected.row_count(), 1);
            let FrameObject::Meta(stage) = get("measured") else {
                panic!()
            };
            assert!(stage.admission().is_admitted("chars"));
            assert!(stage.base().path().plan().kinds().contains(&"Join"));
            assert!(stage
                .base()
                .path()
                .collect()?
                .dataframe()
                .equals(stage.base().dataframe()));
            let FrameObject::Logic(logic) = get("judged") else {
                panic!()
            };
            assert_eq!(logic.history().len(), 1);
            assert_eq!(
                logic.dyad().appearance().fingerprint(),
                stage.base().fingerprint()
            );
            let FrameObject::Base(result) = get("evidence") else {
                panic!()
            };
            assert_eq!(job.pipeline_outputs[1].rows["facts"]["refused"], 1);
            assert_eq!(
                result
                    .dataframe()
                    .dataframe()
                    .column("status")?
                    .str()?
                    .get(0),
                Some("refused")
            );
        }
        Ok(())
    }

    #[test]
    fn standalone_sml_needs_no_graph_query_and_inspection_can_use_a_host_object() -> Result<()> {
        let corpus = Corpus::from_texts(&["one"])?;
        let mut world = corpus.dataset().clone();
        let logic = LogicFrame::open(
            corpus,
            measure(Plan::from_dataset(world.clone()))?,
            &PlanEnv::new(),
            EvalMode::Fit,
        )?;
        world.insert_frame("old", FrameObject::Logic(Arc::new(logic)))?;
        let query =
            gql_return!(matching(node("f").with_label("LogicFrame"), []); f.end as fingerprint);
        let inputs = OculusPipeline::new(world, [])?
            .with_analysis(
                "measured",
                sml(Plan::from_dataset(Dataset::new(
                    tbl_def!((text: ["a","bb"]))?,
                )))?,
            )?
            .with_analysis(
                "read",
                FrameAnalysis::Inspect {
                    logic: "old".into(),
                    query,
                    args: None,
                },
            )?;
        let plan = ShellPlan::new()
            .call("analytics.sml", ExecutionMode::Stream)?
            .with("analysis", "measured")
            .finish()
            .call("analytics.inspect", ExecutionMode::Stream)?
            .with("analysis", "read")
            .finish();
        let run = ShellEvaluator::new("reader")
            .with_oculus(inputs)
            .run(&plan, store())?;
        assert_eq!(run.calls[0].output["rowCount"], 2);
        assert_eq!(run.calls[1].output["rowCount"], 1);
        Ok(())
    }

    #[test]
    fn topology_query_supplies_the_full_frame_even_when_json_is_truncated() -> Result<()> {
        let graph = store();
        let notes = Dataset::new(tbl_def!((text: ["unrelated"]))?);
        let input = "baseframe.gql.matches";
        let frame = meta_frame! {
            model: measurement_model(),
            features: { "chars" => col("b.id").str().len_chars() },
            plan: Plan::from_var(input),
        }?;
        let inputs = OculusPipeline::new(notes, [])?.with_analysis(
            "measured",
            FrameAnalysis::Sml {
                frame: Arc::new(frame),
                env: PlanEnv::new(),
                mode: EvalMode::Fit,
            },
        )?;
        let plan = ShellPlan::new()
            .call("analytics.sml", ExecutionMode::Stream)?
            .with("analysis", "measured")
            .finish()
            .call("analytics.gql", ExecutionMode::Stream)?
            .with("query", "MATCH (a)-[e]->(b) RETURN b.id")
            .finish();
        let run = ShellEvaluator::new("reader")
            .with_oculus(inputs)
            .run(&plan, graph.clone())?;
        assert_eq!(run.calls[1].output["result"]["truncated"], true);
        let world = run.dataset.unwrap();
        let result = world.artifact("measured").unwrap();
        assert_eq!(result.table().row_count(), graph.relationship_count());
        assert!(result.table().column_names().contains(&"chars".to_string()));
        Ok(())
    }

    #[test]
    fn preview_checks_the_full_corpus_before_lifting_a_stage() -> Result<()> {
        let original = Corpus::from_texts(&["same", "other"])?;
        let different = Corpus::from_texts(&["same", "changed"])?;
        let meta = measure(Plan::from_dataset(original.dataset().clone()))?;
        let stage = meta.materialize(&PlanEnv::new().with_preview_rows(1), EvalMode::Preview)?;
        assert!(matches!(
            LogicFrame::from_materialization(different, stage.clone(), Language::new()),
            Err(LogicFrameError::SourceMismatch { .. })
        ));
        LogicFrame::from_materialization(original, stage, Language::new())?;
        Ok(())
    }

    #[test]
    fn preflight_refuses_missing_or_incompatible_frame_inputs() -> Result<()> {
        let world = Dataset::new(tbl_def!((text: ["one"]))?);
        let inputs = OculusPipeline::new(world.clone(), [])?
            .with_analysis("missing-input", sml(Plan::from_var("absent"))?)?
            .with_analysis("first", sml(Plan::from_dataset(world))?)?
            .with_analysis("second", sml(Plan::from_var("first"))?)?;
        let graph = GraphFrame::from_store(store())?;
        let call =
            |op, id| GraphProcedureExpr::new(op, ExecutionMode::Stream).with_input("analysis", id);
        for (op, id, reason) in [
            ("analytics.sml", "missing-input", "absent"),
            ("analytics.hol", "first", "requires analytics.sml"),
            ("analytics.inspect", "unknown", "unbound"),
        ] {
            let error = graph
                .plan()
                .with_oculus(inputs.clone())
                .procedure(call(op, id))
                .compile_task_frame(1)
                .err()
                .expect("invalid binding");
            assert!(error.to_string().contains(reason), "{error}");
        }
        // A producer with the right name but the wrong result type must fail before TaskD starts.
        let error = graph
            .plan()
            .with_oculus(inputs)
            .procedure(call("analytics.sml", "first"))
            .procedure(call("analytics.sml", "second"))
            .compile_task_frame(1)
            .err()
            .expect("MetaFrame supplied as BaseFrame");
        assert!(error.to_string().contains("expected BaseFrame"), "{error}");
        Ok(())
    }
}
