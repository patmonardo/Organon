//! Build one row per Item, then derive a Feature on the same deferred Link.
//! cargo run --locked -p gds --example dataset_bf_grouped
use gds::collections::dataframe::{col, lit, pl::NULL, when};
use gds::collections::dataset::{
    base_frame::api::*, dsl::functions::graph::gql_id, ConceptDriver, Feature, Rows,
};
use gds::tbl_def;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let nodes = tbl_def!(
        (id: ["a", "b", "c"]),
        (label: ["Item", "Item", "Item"]),
        (name: ["alpha", "beta", "gamma"]),
    )?;
    let links = tbl_def!(
        (id: ["ab1", "ab2", "bc"]),
        (source: ["a", "a", "b"]),
        (target: ["b", "b", "c"]),
        (kind: ["USES", "USES", "USES"]),
        (weight: i64 => [1, 2, 3]),
    )?;
    let graph = KnowledgeGraph::new(nodes, links)?;

    // Retain gamma. It has no USES Link. The two Links from alpha to
    // beta are separate observations of the same target.
    let rows = matching(node("a").with_label("Item"), []).optional_path(
        "p",
        node("a"),
        [outgoing("r", node("b")).with_type("USES").fixed()],
    );
    let query = gql_return!(rows;
        id = gql_id("a"),
        item = gql_col("a","name"),
        observations = gql_count(gql_col("r","weight")),
        targets = Reducer::CountDistinct.on(gql_id("b")),
        total = Reducer::Sum.on(gql_col("r","weight")),
        evidence = Reducer::Collect.on(gql_id("r")),
    );
    let grouped = Link::match_pattern(&query, &graph.sources())?;

    // The grouped aliases are now ordinary Polars columns. No observation
    // means an unknown mean. A measured zero would remain zero.
    let mean = Feature::additive(
        "mean_weight",
        when(col("observations").gt(lit(0u32)))
            .then(col("total").true_div(col("observations")))
            .otherwise(lit(NULL)),
    );
    let base = BaseFrame::collect_link(grouped.with_feature(&mean)?)?;
    let replay = Path::from_frames(&base.path().frames()?)?.collect()?;
    assert!(replay.dataframe().equals_with_nulls(base.dataframe(), true));

    let rows = Rows::of_base("items", "uses", &base);
    let means = rows.opt_f64("mean_weight")?;
    let targets = base.dataframe().get_column("targets")?;
    let evidence = base.dataframe().get_column("evidence")?;
    println!("Item     Targets   Mean   Contributing Links");
    for (i, item) in rows.text("item")?.iter().enumerate() {
        let links = evidence.list()?.get_as_series(i).unwrap();
        let ids = links.str()?.no_null_iter().collect::<Vec<_>>();
        let value = means[i].map_or_else(|| "—".into(), |x| format!("{x:.1}"));
        println!(
            "{item:<8} {:>7}   {value:>4}   {}",
            targets.u32()?.get(i).unwrap(),
            ids.join(", ")
        );
    }
    Ok(())
}
