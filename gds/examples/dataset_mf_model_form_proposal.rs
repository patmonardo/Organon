//! The Mind asks what a new Mark would change about it.
//!
//! A reflective Invocation crafts a Mark where the Concept has none: a new sort, a new tag, a new
//! attribute. The kernel does not apply it; it judges it. A proposal is a dry run that comes back
//! as a verdict (`Compatibility`) over the marks and annotations made under the old Form, a
//! diff stated over the sorts the two Forms share, and, where the proposal is not a Taxonomy, the
//! repair that would make it one.
//!
//! Run with:
//!   cargo run -p gds --example dataset_mf_model_form_proposal

use gds::collections::dataset::core::taxonomy::Taxonomy;
use gds::collections::dataset::model::appropriateness::MeaningSchema;

fn s(text: &str) -> String {
    text.to_string()
}

fn edges(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs.iter().map(|(a, b)| (s(a), s(b))).collect()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let tags = Taxonomy::from_edges(edges(&[
        ("N", "word"),
        ("V", "word"),
        ("NN", "N"),
        ("NNS", "N"),
        ("VB", "V"),
    ]))?;

    println!("-- proposals to the tagset --");
    for (what, proposal) in [
        ("add JJ under word", edges(&[("JJ", "word")])),
        (
            "add NNX under NN and NNS (they clashed; now they unify)",
            edges(&[("NNX", "NN"), ("NNX", "NNS")]),
        ),
        (
            "add X and Y both under NN and VB (two equally general sorts: not a Taxonomy)",
            edges(&[("X", "NN"), ("X", "VB"), ("Y", "NN"), ("Y", "VB")]),
        ),
    ] {
        match tags.extended_with(proposal.clone()) {
            Ok((_, diff)) => println!(
                "  {what}\n    -> {}  (added {:?}, unify gained {:?})",
                diff.compatibility(),
                diff.added_sorts,
                diff.unify_gained
            ),
            Err(error) => {
                println!("  {what}\n    -> refused: {error}");
                if error.repair_edges().is_some() {
                    let (_, diff, repairs) = tags.extended_with_repairs(proposal)?;
                    println!(
                        "       repaired by adding {} joins ({:?} ...): {}",
                        repairs.len() / 3,
                        repairs.first().map(|(join, _)| join),
                        diff.compatibility()
                    );
                }
            }
        }
    }

    // Moving a sort changes what a mark under the old tagset meant.
    let moved = Taxonomy::from_edges(edges(&[
        ("N", "word"),
        ("V", "word"),
        ("NN", "V"),
        ("NNS", "N"),
        ("VB", "V"),
    ]))?;
    let diff = tags.diff(&moved)?;
    println!(
        "  move NN under V\n    -> {}  (lost subsumptions {:?})",
        diff.compatibility(),
        diff.lost_subsumptions
    );

    println!("\n-- proposals to the Model's Form --");
    let older = MeaningSchema::new()
        .with_taxonomy(tags.clone())
        .sort("pos", "word")
        .atoms("num", ["sg", "pl"]);
    for (what, newer) in [
        ("add an attribute", older.clone().flag("proper")),
        (
            "add an atom to num",
            MeaningSchema::new()
                .with_taxonomy(tags.clone())
                .sort("pos", "word")
                .atoms("num", ["sg", "pl", "dual"]),
        ),
        (
            "license only nouns at pos",
            MeaningSchema::new()
                .with_taxonomy(tags.clone())
                .sort("pos", "N")
                .atoms("num", ["sg", "pl"]),
        ),
        (
            "drop num",
            MeaningSchema::new()
                .with_taxonomy(tags.clone())
                .sort("pos", "word"),
        ),
    ] {
        let diff = newer.diff(&older)?;
        println!(
            "  {what}\n    -> {}  {:?}",
            diff.compatibility(),
            diff.changes
                .iter()
                .map(|c| format!("{}: {}", c.path, c.change))
                .collect::<Vec<_>>()
        );
    }
    Ok(())
}
