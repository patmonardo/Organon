//! Which two actions does the opening of Kośa 4.02 resume?
//! Kernel / conceptual validity. Read the draft graph from the local
//! Workbook projection on stdin. No catalog, application server or writes.
//! node_modules/.bin/tsx reality/src/logos/kosa-logic/workbooks/04-karma/preview.ts | cargo run -p gds --example dataset_bf_link_kosa
use gds::collections::dataframe::{lit, pl::df, GDSDataFrame};
use gds::collections::dataset::{
    base_frame::{kg::KnowledgeGraph, statement::Statement},
    dsl::functions::graph::{matching, node, outgoing},
};
use gds::gql_return;
use serde::Deserialize;
use std::{collections::BTreeSet, io};

#[derive(Deserialize)]
struct Concept {
    id: String,
    label: String,
}

#[derive(Deserialize)]
struct Claim {
    id: String,
    source: String,
    relation: String,
    target: String,
    metadata: Ground,
}

#[derive(Deserialize)]
struct Ground {
    voice: String,
    evidence: String,
    warrant: String,
}

#[derive(Deserialize)]
struct WorkbookGraph {
    nodes: Vec<Concept>,
    edges: Vec<Claim>,
}

impl WorkbookGraph {
    fn graph(&self) -> Result<KnowledgeGraph, Box<dyn std::error::Error>> {
        let terms = |field: fn(&Concept) -> &String| {
            self.nodes
                .iter()
                .map(|n| field(n).as_str())
                .collect::<Vec<_>>()
        };
        let links = |field: fn(&Claim) -> &String| {
            self.edges
                .iter()
                .map(|e| field(e).as_str())
                .collect::<Vec<_>>()
        };
        Ok(KnowledgeGraph::new(
            GDSDataFrame::new(df!("id" => terms(|n| &n.id), "term" => terms(|n| &n.label))?),
            GDSDataFrame::new(df!(
                "id" => links(|e| &e.id), "kind" => links(|e| &e.relation),
                "source" => links(|e| &e.source), "target" => links(|e| &e.target),
                "voice" => links(|e| &e.metadata.voice), "evidence" => links(|e| &e.metadata.evidence),
                "warrant" => links(|e| &e.metadata.warrant)
            )?),
        )?)
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input: WorkbookGraph = serde_json::from_reader(io::stdin().lock())?;
    let graph = input.graph()?;
    // Read the relation itself before following a second Link. The first
    // answer includes mental action. Only the two products enter the dual.
    let first = matching(
        node("v").with_identity(lit("cetana")),
        [outgoing("r", node("a"))],
    );
    let query = gql_return!(first; r.kind as relation, a.term as action, r.id as claim);
    let first = Statement::new(query, graph.sources()).run(None, None)?;
    println!(
        "What is Cetanā and what does it produce?\n{}",
        first.dataframe()
    );

    let grounds = matching(
        node("a"),
        [outgoing("g", node("b")).with_type("classified_by")],
    );
    let query = gql_return!(grounds; a.term as action, b.term as ground, g.voice as attribution, g.id as claim);
    let grounds = Statement::new(query, graph.sources()).run(None, None)?;
    println!("4.01 · yathākramam (respectively)\n{}", grounds.dataframe());

    let modes = matching(
        node("v").with_identity(lit("cetana")),
        [
            outgoing("p", node("a")).with_type("produces"),
            outgoing("m", node("b")).with_type("has_mode"),
        ],
    );
    let query = gql_return!(modes; a.term as action, b.term as mode, p.id as production, m.id as distribution);
    let modes = Statement::new(query, graph.sources()).run(None, None)?;
    println!("4.02a · pratyekam (each)\n{}", modes.dataframe());

    // Check the actual pairings. Counting three and four rows would miss
    // a transposition of bodily and verbal action.
    fn check(
        table: &GDSDataFrame,
        left: &str,
        right: &str,
        expected: &[(&str, &str)],
    ) -> Result<(), Box<dyn std::error::Error>> {
        let a = table.get_column(left)?;
        let b = table.get_column(right)?;
        let actual: BTreeSet<_> = a.str()?.iter().zip(b.str()?.iter()).collect();
        let wanted = expected.iter().map(|&(x, y)| (Some(x), Some(y))).collect();
        if table.row_count() != expected.len() || actual != wanted {
            return Err(
                format!("Review {left} → {right} in the Workbook. Observed {actual:?}").into(),
            );
        }
        Ok(())
    }
    check(
        &first,
        "relation",
        "action",
        &[
            ("is", "Mental action"),
            ("produces", "Verbal action"),
            ("produces", "Bodily action"),
        ],
    )?;
    check(
        &grounds,
        "action",
        "ground",
        &[
            ("Bodily action", "Basis"),
            ("Verbal action", "Intrinsic nature"),
            ("Mental action", "Origination"),
        ],
    )?;
    check(
        &modes,
        "action",
        "mode",
        &[
            ("Bodily action", "Manifestation"),
            ("Bodily action", "Non-disclosing continuity"),
            ("Verbal action", "Manifestation"),
            ("Verbal action", "Non-disclosing continuity"),
        ],
    )?;
    Ok(())
}
