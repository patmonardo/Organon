//! Which references from a reading list are ready for review?
//!
//! BaseFrame follows typed Links, MetaFrame evaluates a review rule, and
//! LogicFrame carries the resulting selection with its Corpus evidence.
//! Layer: Kernel. Target: conceptual validity through a reproducible selection.
//!
//! cargo run -p gds --example dataset_bf_path_query
use gds::dataframe::prelude::{col, lit, when, GDSExpr, TableBuilder};
use gds::collections::dataset::base_frame::{
    graph_source::{GraphSources, LinkSource, NodeSource},
    statement::Statement,
    BaseFrame,
};
use gds::collections::dataset::dsl::functions::graph::{matching, node, outgoing};
use gds::collections::dataset::{
    corpus::Corpus,
    logic_frame::LogicFrame,
    model::{ModelId, ModelKind, ModelSpec, ModelView},
    plan::{EvalMode, Plan, PlanEnv},
    Dataset,
};
use gds::ml::hol::{
    article_version::ArticleVersion,
    hol_0::{CoreTheory, PairRules},
    hol_2::{boolean, conjunction, decide_boolean_guard, CaseProgram, Clause, Pattern},
    hol_3::CaseTheory,
    interpretation::Interpretation,
    name::Name,
    object_read, object_write,
    repository::Repository,
    term::{Term, TermKind, Variable},
    theory_graph::{NativeTheoryBackend, PackageId, Specification, TheoryGraph},
    types::Type,
};
use std::path::Path;

use gds::{gql_return, meta_frame, tbl_def};

type ExampleResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

const MIN_CHARS: u32 = 25;

fn references(corpus: &Corpus) -> ExampleResult<BaseFrame> {
    // Reuse the Corpus document keys as graph node identities.
    let nodes = corpus
        .dataset()
        .lazy()
        .with_columns_exprs(vec![col("fileid").alias("id")]);
    let links = tbl_def!(
        (id: ["ref-1", "ref-2", "ref-3", "mention-1"]),
        (source: ["doc/0", "doc/0", "doc/0", "doc/0"]),
        (target: ["doc/1", "doc/2", "doc/3", "doc/4"]),
        (kind: ["REFERENCES", "REFERENCES", "REFERENCES", "MENTIONS"]),
    )?;
    println!("Stored Links\n{}", links.dataframe());

    let sources = GraphSources::new(
        NodeSource::from_lazy(nodes)?,
        LinkSource::from_lazy(links.lazy())?,
    );
    let query = matching(
        node("list").with_identity(lit("doc/0")),
        [outgoing("r", node("note")).with_type("REFERENCES")],
    );
    let query = gql_return!(query; note.fileid as fileid, note.text as text);
    Ok(Statement::new(query, sources).run_base(None, None)?)
}

// The first lowering translates the reading-list guard over its two Feature bindings.
fn lower_guard(guard: &Term, and: &Term, bindings: &[&Variable]) -> ExampleResult<GDSExpr> {
    if let TermKind::Variable(variable) = guard.kind() {
        if let Some(binding) = bindings.iter().find(|binding| **binding == variable) {
            return Ok(col(binding.name.component()));
        }
    }
    if let Some((operator, left, right)) = guard.as_binary_application() {
        if operator == and {
            return Ok(lower_guard(left, and, bindings)?.and(lower_guard(right, and, bindings)?));
        }
    }
    Err("unsupported reading-list guard".into())
}

fn lower_review(program: &CaseProgram<'_>, core: &CoreTheory) -> ExampleResult<GDSExpr> {
    let [first, fallback] = program.clauses() else {
        return Err("expected a guarded clause and a fallback".into());
    };
    let Pattern::Pair(left, right) = &first.pattern else {
        return Err("expected a pair of Feature bindings".into());
    };
    let (Pattern::Bind(left), Pattern::Bind(right)) = (&**left, &**right) else {
        return Err("expected named Feature bindings".into());
    };
    if !matches!(fallback.pattern, Pattern::Wildcard(_)) || fallback.guard.is_some() {
        return Err("expected an unconditional wildcard fallback".into());
    }
    let action = |term: &Term| -> ExampleResult<GDSExpr> {
        if term == &boolean(core, true)? {
            Ok(lit("Keep"))
        } else if term == &boolean(core, false)? {
            Ok(lit("Review"))
        } else {
            Err("expected a Boolean review decision".into())
        }
    };
    let guard = lower_guard(
        first.guard.as_ref().ok_or("expected a review guard")?,
        conjunction(core)?,
        &[left, right],
    )?;
    Ok(when(guard)
        .then(action(&first.body)?)
        .otherwise(action(&fallback.body)?))
}

fn main() -> ExampleResult<()> {
    println!("Which references from a reading list are ready for review?\n");
    let corpus = Corpus::from_texts(&[
        "Reading list: graph ML",
        "FastRP uses graph structure.",
        "graph notes",
        "Logistic regression classifies.",
        "A graph tutorial worth reading.",
    ])?;

    println!("1. BaseFrame follows REFERENCES from doc/0.");
    let base = references(&corpus)?;
    let matches = base.dataframe().sort(&["fileid"], Default::default())?;
    let expected = tbl_def!((fileid: ["doc/1", "doc/2", "doc/3"]))?;
    assert!(matches.select_columns(&["fileid"])?.equals(&expected));
    println!("Matched documents\n{}", matches.dataframe());
    println!("doc/4 is linked by MENTIONS, so it never enters the review.");

    println!("\n2. MetaFrame computes Features and applies the review rule.");
    println!(
        "Keep a note if it contains the literal 'graph' and has at least {MIN_CHARS} characters."
    );
    // Bind the query result back to the original document keys and source text.
    let candidates = corpus.revise(&Dataset::new(base.dataframe().clone()))?;
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ml/hol/theories");
    let repository = Repository::open_source(path)?;
    let base_theory = repository.import(
        &mut TheoryGraph::default(),
        &Specification {
            package: PackageId {
                name: "base".into(),
                version: vec![1, 221],
            },
            checksum: None,
            imports: Default::default(),
            interpretation: Interpretation::natural(),
        },
    )?;
    let theorems = base_theory.article().thms(&NativeTheoryBackend);
    let core = CoreTheory::from_theorems(theorems)?;
    let pairs = PairRules::from_theorems(core.universal_rules(), theorems)?;
    let input_type = pairs.product_type(Type::bool(), Type::bool());
    let mentions_graph = Variable::new(Name::global("mentions_graph"), Type::bool());
    let long_enough = Variable::new(Name::global("long_enough"), Type::bool());
    let operator = conjunction(&core)?.clone();
    let guard = Term::apply(
        Term::apply(operator, Term::variable(mentions_graph.clone()))?,
        Term::variable(long_enough.clone()),
    )?;
    let program = CaseProgram::new(
        &pairs,
        input_type.clone(),
        Type::bool(),
        vec![
            Clause {
                pattern: Pattern::pair(Pattern::Bind(mentions_graph), Pattern::Bind(long_enough)),
                guard: Some(guard),
                body: boolean(&core, true)?,
            },
            Clause {
                pattern: Pattern::Wildcard(input_type),
                guard: None,
                body: boolean(&core, false)?,
            },
        ],
    )?;
    let action = lower_review(&program, &core)?;
    let theory = CaseTheory::from_theorems(&core, &pairs, theorems)?;
    let mut theorem = None;
    let article = object_write::derive_article(ArticleVersion::V6, theorems, || {
        let proved = theory.prove_pair_fallback(&program)?;
        theorem = Some(proved.clone());
        Ok(proved)
    })?;
    let theorem = theorem.ok_or("missing preservation theorem")?;
    let checked = object_read::read_text(&article)?;
    assert_eq!(checked.exports.len(), 1);
    let replayed = &checked
        .exports
        .values()
        .next()
        .ok_or("missing replayed theorem")?
        .theorem;
    assert!(replayed.hypotheses().is_empty());
    assert_eq!(replayed.axioms(), theorem.axioms());
    if let Some(path) = std::env::args_os().nth(1) {
        std::fs::write(path, &article)?;
    }
    println!("Replayed the quantified case preservation theorem.");

    let meta = meta_frame! {
        model: ModelSpec {
            id: ModelId("model:reading-list-review".into()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Features,
            output: ModelView::Features,
            description: None,
        },
        features: {
            "chars" => col("text").str().len_chars(),
            "mentions_graph" => col("text").str().contains_literal(lit("graph")),
            "long_enough" => col("chars").gt_eq(lit(MIN_CHARS)),
        },
        plan: Plan::from_base(base).with_columns([action.clone().alias("action")]),
    }?;

    let logic = LogicFrame::open(candidates, meta, &PlanEnv::new(), EvalMode::Fit)?;
    let realized = logic.realized().expect("materialized LogicFrame");
    println!(
        "Admitted Features: {}",
        realized.admission().admitted().join(", ")
    );
    let result = logic.dyad().appearance();
    let feature_values = result
        .dataframe()
        .select_columns(&["fileid", "chars", "mentions_graph", "long_enough", "action"])?
        .sort(&["fileid"], Default::default())?;
    let ids = feature_values.column("fileid")?;
    let mentions = feature_values.column("mentions_graph")?;
    let long = feature_values.column("long_enough")?;
    let actions = feature_values.column("action")?;
    assert_eq!(feature_values.height(), 3);
    // Check the lowered rule for the whole column before replaying each proof.
    assert!(mentions.and(&long)?.equals(&actions.eq("Keep")?));
    println!("3. Compare the HOL₂ cases and HOL₃ theorem with the lowered Plan.");
    println!("{}", feature_values.dataframe());
    for (row, (expected_id, expected_action)) in
        [("doc/1", "Keep"), ("doc/2", "Review"), ("doc/3", "Review")]
            .into_iter()
            .enumerate()
    {
        let mention = boolean(
            &core,
            mentions
                .get_index(row)?
                .extract_bool()
                .ok_or("missing mentions_graph Feature")?,
        )?;
        let length = boolean(
            &core,
            long.get_index(row)?
                .extract_bool()
                .ok_or("missing long_enough Feature")?,
        )?;
        let (verified_clause, verified_value) =
            theory.check_pair_selection(&theorem, mention.clone(), length.clone())?;
        let input = pairs.mk_pair(mention, length)?;
        let evaluation =
            program.evaluate(&core, &input, |guard| decide_boolean_guard(&core, guard))?;
        let (clause, value) = evaluation.selected().ok_or("missing review decision")?;
        assert_eq!(verified_clause, u64::try_from(clause)?);
        assert_eq!(&verified_value, value);
        let action = if value == &boolean(&core, true)? {
            "Keep"
        } else {
            "Review"
        };
        assert_eq!(ids.get_index(row)?.extract_str(), Some(expected_id));
        assert_eq!(actions.get_index(row)?.extract_str(), Some(action));
        assert_eq!(action, expected_action);
        println!("{expected_id} chose clause {} ({action})", clause + 1);
    }

    // The final computation still starts at the graph query.
    assert!(result.path().plan().kinds().contains(&"Join"));
    let replay = result.path().collect()?;
    assert!(replay.dataframe().equals(result.dataframe()));
    println!("Path replay reproduced the graph match and review actions.");
    let pairs_to_check = [(true, true), (true, false), (false, true), (false, false)];
    let boolean_pairs = TableBuilder::new()
        .with_bool_column("mentions_graph", &pairs_to_check.map(|(m, _)| m))
        .with_bool_column("long_enough", &pairs_to_check.map(|(_, l)| l))
        .build()?;
    let decisions = boolean_pairs.with_columns(&[action.alias("action")])?;
    let actions = decisions.column("action")?;
    for (row, (mention, length)) in pairs_to_check.into_iter().enumerate() {
        let (clause, value) = theory.check_pair_selection(
            &theorem,
            boolean(&core, mention)?,
            boolean(&core, length)?,
        )?;
        let action = if value == boolean(&core, true)? {
            "Keep"
        } else {
            "Review"
        };
        assert_eq!(actions.get_index(row)?.extract_str(), Some(action));
        println!("({mention}, {length}) → clause {} ({action})", clause + 1);
    }
    Ok(())
}
