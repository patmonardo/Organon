//! Which references from a reading list are ready for review?
//!
//! BaseFrame follows typed Links, MetaFrame evaluates a review rule, and
//! LogicFrame carries the resulting selection with its Corpus evidence.
//! Layer: Kernel. Target: conceptual validity through a reproducible selection.
//!
//! cargo run -p gds --example dataset_baseframe_query
use gds::collections::dataframe::{col, lit, GDSDataFrame};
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
use gds::{gql_return, meta_frame, tbl_def};

const MIN_CHARS: u32 = 25;

fn references(corpus: &Corpus) -> Result<BaseFrame, Box<dyn std::error::Error>> {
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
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
    let ids: Vec<_> = matches
        .dataframe()
        .column("fileid")?
        .str()?
        .into_iter()
        .collect();
    assert_eq!(ids, [Some("doc/1"), Some("doc/2"), Some("doc/3")]);
    println!("Matched documents\n{}", matches.dataframe());
    println!("doc/4 is linked by MENTIONS, so it never enters the review.");

    println!("\n2. MetaFrame computes Features and applies the review rule.");
    println!(
        "Keep a note if it contains the literal 'graph' and has at least {MIN_CHARS} characters."
    );
    // Bind the query result back to the original document keys and source text.
    let candidates = corpus.revise(&Dataset::new(base.dataframe().clone()))?;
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
        plan: Plan::from_base(base)
            .select_where("mentions_graph")
            .select_where("long_enough"),
    }?;

    let logic = LogicFrame::open(candidates, meta, &PlanEnv::new(), EvalMode::Fit)?;
    let realized = logic.realized().expect("materialized LogicFrame");
    println!(
        "Admitted Features: {}",
        realized.admission().admitted().join(", ")
    );
    let result = logic.dyad().appearance();
    let computed = result.link().lazyframe().clone().collect()?;
    let feature_values = GDSDataFrame::new(computed)
        .select_columns(&["fileid", "chars", "mentions_graph", "long_enough"])?
        .sort(&["fileid"], Default::default())?;
    println!(
        "Feature values before the Plan filters rows\n{}",
        feature_values.dataframe()
    );

    println!("\n3. LogicFrame carries the selected document with its Corpus evidence.");
    println!(
        "Ready for review\n{}",
        result
            .dataframe()
            .select_columns(&["fileid", "text"])?
            .dataframe()
    );
    let selected = logic.corpus().dataset().table().dataframe();
    assert_eq!(selected.height(), 1);
    assert_eq!(selected.column("fileid")?.str()?.get(0), Some("doc/1"));
    println!(
        "Corpus: {} matched references → {} ready for review.",
        matches.row_count(),
        selected.height()
    );

    // The final computation still starts at the graph query.
    let operations = result.path().plan().kinds();
    assert!(operations.contains(&"Join") && operations.contains(&"Filter"));
    let replay = result.path().collect()?;
    assert!(replay.dataframe().equals(result.dataframe()));
    println!("Path replay reproduced the result, from the graph match through the review filters.");
    Ok(())
}
