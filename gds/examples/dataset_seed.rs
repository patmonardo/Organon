//! Read the Model source directory and judge a proposed file Corpus.
//! Run with cargo run -p gds --example dataset_seed
use gds::collections::dataset::{
    core::{frame::ConceptDriver, table::Rows, taxonomy::Taxonomy},
    corpus::{Corpus, CorpusFrames, LayerForm, ValueReading},
    language::{tagger::LookupTagger, tokenizer::RegexpTokenizer, Language},
    meta_frame::MetaFrame,
    parse_featstruct,
    plan::{EvalMode, Plan, PlanEnv},
    FeatStruct, FeatValue, MeaningSchema, Model, ModelSpec, ModelTable, Row, SeedForce,
    SeedMediator, SeedViability,
};
use std::{error::Error, fs, path::Path};

fn main() -> Result<(), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/collections/dataset/model");
    let mut entries = Vec::new();
    for entry in fs::read_dir(&root)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let kind = if file_type.is_dir() {
            "Directory"
        } else if file_type.is_file() {
            if entry.path().extension().is_some_and(|ext| ext == "rs") {
                "RustSource"
            } else {
                "File"
            }
        } else {
            "Other"
        };
        entries.push((
            entry
                .file_name()
                .into_string()
                .map_err(|_| "non-UTF-8 name")?,
            kind,
        ));
    }
    entries.sort();
    let hierarchy = Taxonomy::from_edges(
        [
            ("Directory", "Entry"),
            ("File", "Entry"),
            ("RustSource", "File"),
            ("Other", "Entry"),
        ]
        .map(|(a, b)| (a.to_owned(), b.to_owned())),
    )?;
    let form = MeaningSchema::new()
        .with_taxonomy(hierarchy)
        .atoms("name", entries.iter().map(|(name, _)| name.clone()))
        .sort("kind", "Entry")
        .flag("test_marker");
    let mut material = ModelTable::define(form.clone(), Some("name"))?;
    let mut marked = Vec::new();
    for (name, kind) in &entries {
        let mut row = Row::from([
            ("name".into(), name.clone().into()),
            ("kind".into(), (*kind).into()),
        ]);
        if *kind == "RustSource" {
            // Literal marker only. This does not parse or execute the tests.
            let present = fs::read_to_string(root.join(name))?.contains("#[test]");
            row.insert("test_marker".into(), present.into());
            if present {
                marked.push((name.clone(), name.clone()));
            }
        }
        material.insert(row)?;
    }

    let spec = ModelSpec::features("source-files");
    let seed = FeatStruct::dict([("kind".into(), FeatValue::text("File"))].into());
    println!("{} ({} entries)", root.display(), material.len());
    for force in [SeedForce::Axiom, SeedForce::Focus] {
        let discriminator = spec.discriminator(&form, &seed, force)?;
        let judgment = discriminator.viability(&material)?;
        println!("{force:?}  {:?}", judgment.conclusion());
        for (row, verdict) in judgment.evidence() {
            println!("  {:?}  {:?}  {verdict:?}", row["name"], row["kind"]);
        }
        if judgment.conclusion() == SeedViability::Viable {
            let mediator = SeedMediator::new(&judgment, "kind")?;
            let layer = LayerForm::from_seed(&mediator)?.with_reading(ValueReading::After('/'));
            println!(
                "  Proposed layer {} under {} with {} witnesses",
                layer.layer(),
                layer.licensed(),
                mediator.witnesses().count()
            );

            // The documents are entry names. Reuse the directory observations
            // as annotations, including those that fell outside the focus.
            let names: Vec<_> = entries.iter().map(|(name, _)| name.as_str()).collect();
            let mut corpus = Corpus::from_texts(&names)?;
            let kinds = entries
                .iter()
                .map(|(name, kind)| (name.clone(), (*kind).to_owned()));
            corpus.annotate_tags(
                &RegexpTokenizer::new("(?s).+")?,
                &LookupTagger::new(kinds.collect()),
                &layer.provenance("read_dir", "file type and extension")?,
            )?;
            let frames = CorpusFrames::new(corpus, vec![layer]);
            let rules = frames.rules()?;
            let kind = rules.layer("kind").ok_or("missing kind rules")?;
            for (specific, general) in kind.implications() {
                println!("  Rule  {specific} implies {general}");
            }
            let grounds = rules.ground(&frames.corpus)?;
            let judged = grounds.layer("kind").ok_or("missing kind valuation")?;
            let files = judged.witnesses("File")?;
            println!(
                "  Grounds  File witnesses = {}, refused = {}",
                files.row_count(),
                judged.refused().row_count()
            );
            // Check the identities, since equal counts could hide a swapped entry.
            let mut actual = Rows::of_base("corpus", "files", &files).text("raw_value")?;
            let mut expected = Vec::new();
            for row in mediator.witnesses() {
                let (FeatValue::Text(name), FeatValue::Text(kind)) = (&row["name"], &row["kind"])
                else {
                    return Err("expected text for the entry name and kind".into());
                };
                expected.push(format!("{name}/{kind}"));
            }
            actual.sort();
            expected.sort();
            assert_eq!(actual, expected);
            assert_eq!(
                files.row_count() + judged.refused().row_count(),
                entries.len()
            );
            assert!(judged.stale_guidelines().is_empty());
        }
    }

    // Now form a new Corpus. The same File rule applies, but this Seed
    // also requires evidence of a test marker in the same source file.
    let seed =
        parse_featstruct("[kind=File, +test_marker]").map_err(|err| err.message().to_owned())?;
    let principle = spec.discriminator(&form, &seed, SeedForce::Focus)?;
    let judgment = principle.viability(&material)?;
    if judgment.conclusion() == SeedViability::Viable {
        let mediator = SeedMediator::new(&judgment, "kind")?;
        let mut initial = CorpusFrames::from_seed(&mediator, "name")?;
        // Adding a possible classification supplies no new observations.
        initial.expand_rules(
            "kind",
            [("GeneratedRustSource".into(), "RustSource".into())],
        )?;
        let saved = initial.frames()?;
        let restored = CorpusFrames::from_frames(&saved)?;
        let corpus = &restored.corpus;
        assert_eq!(corpus.spec().principle(), Some(mediator.principle()));
        let expanded = restored.rules()?;
        let kind = expanded
            .layer("kind")
            .ok_or("missing expanded kind layer")?;
        assert!(kind.cases().contains("GeneratedRustSource"));
        println!("  Expanded rule  GeneratedRustSource implies RustSource");
        assert_eq!(corpus.document_texts()?, marked);
        assert_eq!(corpus.annotation_count(), 0);
        println!("Corpus  {}  {}", corpus.spec().subject, corpus.spec().scope);
        println!(
            "  {} documents, {} annotations",
            corpus.document_count(),
            corpus.annotation_count()
        );
        for (key, _) in corpus.document_texts()? {
            println!("  {key}");
        }

        // Ask about the file kind on the selected documents, then carry
        // that mark back to the entire directory, including unmarked files.
        let source = Model::of_sort("source", form.clone(), "kind", "RustSource")?;
        let stage = MetaFrame::build(
            spec.clone(),
            None,
            vec![source.as_feature("is_source")?],
            Plan::from_dataset(corpus.dataset().clone()),
        )?
        .with_schema(form.clone())
        .materialize(&PlanEnv::new(), EvalMode::Fit)?;
        let mut language = Language::new();
        let id = language.add_feature(corpus, &stage, "is_source")?;
        let reopened = Language::from_frames(&language.frames()?)?;
        let structure = reopened.structure(&id).ok_or("missing source Structure")?;
        let predicate = structure.as_feature(corpus, &form, "is_rust")?;
        let directory = MetaFrame::build(
            ModelSpec::features("directory"),
            None,
            vec![predicate],
            Plan::from_base(material.appearance()?),
        )?
        .with_schema(form)
        .materialize(&PlanEnv::new(), EvalMode::Fit)?;
        let reflection = directory.reflect_feature("is_rust")?;
        let names = Rows::of("model", "entries", directory.appearance().table()).text("name")?;
        let mut recognized = Vec::new();
        for (row, name) in names.into_iter().enumerate() {
            if reflection.singular(row)?.ok_or("missing kind")? {
                recognized.push(name);
            }
        }
        recognized.sort();
        let expected: Vec<_> = entries
            .iter()
            .filter(|(_, kind)| *kind == "RustSource")
            .map(|(name, _)| name.clone())
            .collect();
        assert_eq!(recognized, expected);
        println!(
            "Language  {} witnesses, predicate recognizes {} Rust sources among {} entries",
            corpus.document_count(),
            recognized.len(),
            entries.len()
        );
    } else {
        assert!(marked.is_empty());
        println!("No files witnessed the second Seed");
    }
    Ok(())
}
