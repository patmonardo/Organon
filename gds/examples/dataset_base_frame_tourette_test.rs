//! Kernel experiment in conceptual validity. A gate determines which candidate
//! response appears. The title refers to a conversation joke about biting one's
//! tongue. The example models a software gate.
use gds::collections::dataframe::lit;
use gds::collections::dataset::{
    base_frame::{kg::KnowledgeGraph, statement::Statement},
    dsl::functions::graph::{matching, node},
};
use gds::{gql_return, tbl_def};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let candidates = tbl_def!(
        (id: ["impulse", "restraint"]),
        (label: ["Candidate", "Candidate"]),
        (response: ["Say the first thing that comes to mind", "Pause"]),
        (gate: ["hold", "allow"])
    )?;
    let graph = KnowledgeGraph::new(candidates, KnowledgeGraph::empty()?.links().clone())?;
    println!("Both candidate responses are available to the Path.");
    println!("{}", graph.nodes().dataframe());

    let query = gql_return!(matching(node("c").with_label("Candidate")
        .with_property("gate", lit("allow")), []);
        c.id as candidate, c.response as response);
    let base = Statement::new(query, graph.sources()).run_base(None, None)?;
    println!("The gate allows only the response marked allow.");
    println!("Appearance at Node\n{}", base.dataframe().dataframe());

    let replay = base.path().collect()?;
    println!("Path replay\n{}", replay.dataframe().dataframe());

    let output = base.dataframe().dataframe();
    let selected = output.column("candidate")?.str()?;
    if output.height() != 1
        || selected.get(0) != Some("restraint")
        || replay.dataframe().fingerprint() != base.fingerprint()
    {
        return Err("gate test failed: expected only restraint, including on replay".into());
    }
    println!("PASS. Pause appears on the first run and on replay.");
    Ok(())
}
