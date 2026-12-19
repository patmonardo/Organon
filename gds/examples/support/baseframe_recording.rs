//! Collect the two independent experiments in Doctrine 034 for the TS Workbench.
use gds::collections::dataframe::{lit, GDSDataFrame, GDSIrPlan};
use gds::collections::dataset::{
    base_frame::{compute::Runner, kg::KnowledgeGraph, statement::Statement},
    dsl::functions::graph::{incoming, matching, node, outgoing},
};
use gds::{gql_return, tbl_def};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::error::Error;

#[path = "doctrine_fixture.rs"]
mod doctrine_fixture;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn profile(frame: &GDSDataFrame) -> Result<Vec<Value>> {
    frame
        .column_names()
        .into_iter()
        .map(|name| {
            let series = frame.get_column(&name)?;
            Ok(json!({
                "name": name, "dtype": format!("{:?}", series.dtype()),
                "nulls": series.null_count(), "distinct": series.n_unique()?,
            }))
        })
        .collect()
}

// Preserve each IR operation's own schema. Optimization can remove or combine
// operations, so the two traversals have independent positions.
fn operations(plan: &GDSIrPlan) -> Vec<Value> {
    plan.nodes()
        .iter()
        .map(|node| {
            let fields: Vec<_> = node
                .schema()
                .iter()
                .map(|(name, dtype)| json!({"name": name.as_str(), "dtype": format!("{dtype:?}")}))
                .collect();
            json!({"kind": node.kind(), "reads": node.column_references(), "fields": fields})
        })
        .collect()
}

fn plans(runner: &Runner) -> Result<Value> {
    let base = runner.base().ok_or("Missing collected result")?;
    let fingerprint = base.node().fingerprint();
    let replay = base.path().collect()?.fingerprint();
    assert_eq!(fingerprint, replay);
    let resolved = base.plan().resolved()?;
    let optimized = base.plan().optimized()?;
    assert_eq!(resolved.schema().as_ref(), optimized.schema().as_ref());
    assert_eq!(resolved.schema().as_ref(), &base.dataframe().schema());
    let lazy = base.lazyframe().plan();
    let steps: Vec<_> = lazy
        .nodes()
        .iter()
        .map(|node| {
            let exprs = node.exprs();
            let reads: BTreeSet<_> = exprs
                .iter()
                .flat_map(|expr| (*expr).clone().meta().root_names())
                .map(|name| name.to_string())
                .collect();
            let expressions: Vec<_> = exprs.iter().map(|expr| format!("{expr:?}")).collect();
            json!({"kind": node.kind(), "reads": reads, "expressions": expressions})
        })
        .collect();
    Ok(json!({
        "columns": profile(base.dataframe())?,
        "lazy": steps,
        "resolvedOps": operations(&resolved),
        "optimizedOps": operations(&optimized),
        "authored": base.plan().explain(false)?,
        "optimized": base.plan().explain(true)?,
        "result": fingerprint, "replay": replay,
    }))
}

fn text_rows(frame: &GDSDataFrame, fields: &[&str]) -> Result<Vec<Value>> {
    let mut rows = vec![json!({}); frame.row_count()];
    for field in fields {
        let column = frame.get_column(field)?;
        for (row, value) in rows.iter_mut().zip(column.str()?.iter()) {
            row[*field] = json!(value.ok_or("Missing graph property")?);
        }
    }
    Ok(rows)
}

fn lemma_walks() -> Result<Value> {
    let nodes = tbl_def!(
        (id: ["t1", "t2", "run"]),
        (label: ["Token", "Token", "Lemma"]),
        (form: ["runs", "ran", "run"]),
    )?;
    let links = tbl_def!(
        (id: ["a", "b", "c"]),
        (source: ["t1", "t1", "t2"]),
        (target: ["run", "run", "run"]),
        (kind: ["HAS_LEMMA", "HAS_LEMMA", "HAS_LEMMA"]),
    )?;
    let graph = KnowledgeGraph::new(nodes.clone(), links.clone())?;
    let start = node("t")
        .with_label("Token")
        .with_identity(lit("t1"))
        .with_property("form", lit("runs"));
    let pattern = matching(
        start,
        [
            outgoing("r", node("m").with_label("Lemma")).with_type("HAS_LEMMA"),
            incoming("s", node("t")).with_type("HAS_LEMMA"),
        ],
    );
    let query = gql_return!(pattern; t.id as token, r.id as first, m.id as lemma, s.id as second);
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    runner.run()?;
    let rows = text_rows(
        runner.base().unwrap().dataframe(),
        &["token", "first", "lemma", "second"],
    )?;
    assert_eq!(rows.len(), 2);
    for (index, row) in rows.iter().enumerate() {
        for (field, alias) in [
            ("token", "t"),
            ("first", "r"),
            ("lemma", "m"),
            ("second", "s"),
        ] {
            let binding = runner.provenance()[index]
                .binding(alias)
                .ok_or("Missing walk binding")?;
            assert_eq!(row[field].as_str(), binding.id.as_deref());
        }
    }
    Ok(json!({
        "sources": {"nodes": profile(&nodes)?, "links": profile(&links)?},
        "nodes": text_rows(&nodes, &["id", "label", "form"])?,
        "links": text_rows(&links, &["id", "source", "target", "kind"])?,
        "rows": rows, "plan": plans(&runner)?,
    }))
}

pub fn write(runner: &Runner, tokens: &GDSDataFrame) -> Result<()> {
    let mut rows = Vec::new();
    for (i, group) in runner.provenance().iter().enumerate() {
        let cells = runner.trace_row(i)?;
        let ids = group
            .rows()
            .map(|row| {
                row.binding("t")
                    .and_then(|t| t.id.as_deref())
                    .ok_or("Missing Token binding")
            })
            .collect::<std::result::Result<Vec<_>, _>>()?;
        rows.push(json!({
            "word": cells["word"].value.str()?.get(0),
            "count": cells["n"].value.get(0)?.try_extract::<u64>()?,
            "probability": cells["p"].value.f64()?.get(0),
            "bits": cells["bits"].value.f64()?.get(0),
            "ids": ids,
        }));
    }
    let recording = json!({
        "walks": lemma_walks()?,
        "surprisal": {
            "sources": {"nodes": profile(tokens)?},
            "tokens": text_rows(tokens, &["id", "label", "word"])?,
            "rows": rows, "plan": plans(runner)?,
        }
    });
    doctrine_fixture::record(recording)
}
