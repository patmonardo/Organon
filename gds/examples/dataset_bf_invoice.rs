//! Two GQL queries joined by a Feature, with no intermediate graph to write.
//! cargo run --locked -p gds --example dataset_bf_invoice -- 1350
//! Change 1350 to 1250 or missing. All prices are integer cents.

use gds::collections::dataframe::{col, lit, pl::DataType};
use gds::collections::dataset::{
    base_frame::api::{
        gql_col, gql_return, matching, node, outgoing, BaseFrame, KnowledgeGraph, Link, Path,
    },
    core::{ConceptDriver, FrameSchema},
    directory, Feature, Rows, Table,
};
use gds::frame_schema;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let billed = match args.next().as_deref() {
        None => Some(1350),
        Some("missing") => None,
        Some(value) => Some(value.parse::<i64>()?),
    };
    if args.next().is_some() || billed.is_some_and(|amount| amount < 0) {
        return Err("expected one nonnegative price in cents or 'missing'".into());
    }

    let graph = sample_lines(billed)?;
    let review = exceptions(&declarations()?, &graph)?;

    // Round-trip the Path through its in-memory frames, then rerun both
    // matches and the Feature. Compare missing prices as well as known ones.
    let reopened = Path::from_frames(&review.path().frames()?)?;
    let replay = reopened.collect()?;
    if !replay
        .dataframe()
        .equals_with_nulls(review.dataframe(), true)
    {
        return Err("reopened Path disagrees with the price review".into());
    }
    report(&review, graph.links().row_count())
}

// The Directory requires the computed flag. The open declaration leaves
// room for the two price columns that explain each answer.
fn declarations() -> Result<BaseFrame> {
    Ok(directory::build_with([
        frame_schema! { Line { id: String, label: String, cents: Int64 } },
        FrameSchema::open(
            "PriceCheck",
            [
                ("id", DataType::String),
                ("source", DataType::String),
                ("target", DataType::String),
                ("same_price", DataType::Boolean),
            ],
        ),
    ])?)
}

fn exceptions(directory: &BaseFrame, graph: &KnowledgeGraph) -> Result<BaseFrame> {
    // Each invoice line points to the purchase order line it bills.
    let lines = graph.sources();
    let pairs = matching(
        node("i").with_label("InvoiceLine"),
        [outgoing("r", node("p").with_label("OrderLine")).with_type("BILLS")],
    );
    let query = gql_return!(pairs; r.id as id, i.id as source, p.id as target,
        r.kind as kind, i.cents as billed, p.cents as agreed);
    let same_price = Feature::additive("same_price", col("billed").eq(col("agreed")));
    let checks = Link::match_pattern(&query, &lines)?.with_feature(&same_price)?;

    // MATCH can traverse the computed Links directly. Unknown prices stay
    // unknown in the result and go to review alongside known discrepancies.
    let checked = directory::graph_sources(
        directory,
        ("/schemas/Line", lines.nodes),
        ("/schemas/PriceCheck", checks.graph_links()?),
    )?;
    let review = matching(node("i"), [outgoing("r", node("p")).with_type("BILLS")])
        .where_expr(gql_col("r", "same_price").fill_null(lit(false)).not());
    let query = gql_return!(review; i.id as invoice, p.id as purchase_order,
        r.id as witness, r.billed as billed, r.agreed as agreed, r.same_price as same_price);
    Ok(BaseFrame::match_pattern(&query, &checked)?)
}

fn report(review: &BaseFrame, total: usize) -> Result<()> {
    let rows = Rows::of_base("invoice", "review", review);
    let prices = rows.opt_i64("billed")?;
    let agreed = rows.opt_i64("agreed")?;
    let marks = rows.opt_bool("same_price")?;
    let ids = rows.text("witness")?;
    let show = |price: Option<i64>| price.map_or_else(|| "?".into(), |p| p.to_string());
    println!("Price review  {} of {total} lines", rows.len());
    for (i, (invoice, order)) in rows
        .text_pairs("invoice", "purchase_order")?
        .iter()
        .enumerate()
    {
        let reason = match marks[i] {
            Some(false) => "different prices",
            None => "missing price",
            Some(true) => return Err("a matching price reached review".into()),
        };
        println!(
            "{invoice} --[{}]--> {order}  billed {}  agreed {}  ({reason})",
            ids[i],
            show(prices[i]),
            show(agreed[i])
        );
    }
    Ok(())
}

fn sample_lines(billed: Option<i64>) -> Result<KnowledgeGraph> {
    let nodes = Table::new("lines")
        .text("id", ["INV-7/1", "INV-7/2", "PO-3/1", "PO-3/2"])
        .text(
            "label",
            ["InvoiceLine", "InvoiceLine", "OrderLine", "OrderLine"],
        )
        .opt_i64("cents", vec![Some(800), billed, Some(800), Some(1250)])
        .build()?;
    let links = Table::new("charges")
        .text("id", ["charge-1", "charge-2"])
        .text("source", ["INV-7/1", "INV-7/2"])
        .text("target", ["PO-3/1", "PO-3/2"])
        .text("kind", ["BILLS", "BILLS"])
        .build()?;
    Ok(KnowledgeGraph::new(nodes, links)?)
}
