//! ALE's own HPSG signature through our Taxonomy and Signature, and what it costs.
//!
//! Reads the signature of `ref/ale/files/grammars/hpsg.pl` (132 sorts, 147 subtype edges, 83
//! feature declarations: the real thing, not a toy), builds the `Taxonomy` (a closure table
//! and a join that checks bounded completeness) and the `Signature` (appropriateness by
//! joins), and runs descriptions over it. Then it scales the signature by copying it, to see
//! how the join-based checks grow against the pair loop they replaced.
//!
//! Run in release; the numbers mean nothing from a debug build:
//!   cargo run --release -p gds --example ale_signature_timing [path-to-grammar.pl]

use std::time::Instant;

use gds::collections::dataset::core::dag::Dag;
use gds::collections::dataset::language::ale::AleSignature;
use gds::collections::dataset::language::description::Description;
use gds::collections::dataset::language::signature::Signature;
use gds::collections::dataset::language::taxonomy::BOT;

fn time<T>(f: impl FnOnce() -> T) -> (T, f64) {
    let start = Instant::now();
    let out = f();
    (out, start.elapsed().as_secs_f64() * 1000.0)
}

/// `copies` disjoint copies of a signature under one `bot`: the first keeps its names, the
/// others are prefixed. Disjoint copies are bounded complete if the original is.
fn replicated(read: &AleSignature, copies: usize) -> AleSignature {
    let mut out = AleSignature::default();
    for copy in 0..copies {
        let rename = |name: &str| {
            if copy == 0 || name == BOT {
                name.to_string()
            } else {
                format!("c{copy}_{name}")
            }
        };
        out.edges
            .extend(read.edges.iter().map(|(a, b)| (rename(a), rename(b))));
        out.intro.extend(
            read.intro
                .iter()
                .map(|(sort, feature, value)| (rename(sort), rename(feature), rename(value))),
        );
        out.types.extend(read.types.iter().map(|t| rename(t)));
    }
    out
}

/// The pair loop the join replaced: every pair of sorts, its most general common subsorts.
fn pair_loop(edges: &[(String, String)]) -> usize {
    let mut dag = Dag::from_edges(edges.iter().cloned()).expect("acyclic");
    dag.add_node(BOT.to_string());
    for root in dag.roots() {
        if root != BOT {
            dag.add_edge(root, BOT.to_string()).unwrap();
        }
    }
    let sorts: Vec<&String> = dag.nodes().collect();
    let mut ambiguous = 0;
    for (at, a) in sorts.iter().enumerate() {
        for b in &sorts[at + 1..] {
            if dag.greatest_common_below(a, b).len() > 1 {
                ambiguous += 1;
            }
        }
    }
    ambiguous
}

fn main() {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "../ref/ale/files/grammars/hpsg.pl".to_string());
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{path}: {e} (run from gds/, or pass a path)"));

    let (read, parse_ms) = time(|| AleSignature::parse(&text).expect("parsed"));
    println!(
        "{path}: {} sorts, {} subtype edges, {} feature declarations (parsed in {parse_ms:.2} ms)\n",
        read.types.len(),
        read.edges.len(),
        read.intro.len()
    );

    // ---- the real HPSG signature --------------------------------------------------------
    let (taxonomy, taxonomy_ms) = time(|| read.taxonomy().expect("bounded complete"));
    let (table, table_ms) = time(|| taxonomy.unify_table().expect("unify table"));
    let (signature, signature_ms) = time(|| read.signature().expect("signature"));
    let (loop_ambiguous, loop_ms) = time(|| pair_loop(&read.edges));
    println!("the HPSG signature, as ALE's grammar writes it:");
    println!("  Taxonomy (closure + bounded-completeness join)  {taxonomy_ms:>9.2} ms   ({} sorts incl. bot)", taxonomy.len());
    println!(
        "  the pair loop it replaced (finds {loop_ambiguous} ambiguous)     {loop_ms:>9.2} ms"
    );
    println!(
        "  unify table                                     {table_ms:>9.2} ms   ({} pairs)",
        table.height()
    );
    println!("  Signature (approp, introducers, acyclicity)     {signature_ms:>9.2} ms");
    println!(
        "  e.g. approp(ne_list_synsem, hd) = {:?}, tl = {:?}",
        signature.approp("ne_list_synsem", "hd"),
        signature.approp("ne_list_synsem", "tl")
    );
    println!("  e.g. verb has {:?}\n", signature.features("verb"));

    // ---- descriptions over it -----------------------------------------------------------
    println!("descriptions over the HPSG signature (type inference fills in the structure):");
    for text in [
        "verb",
        "sign",
        "phrase, synsem:loc:cat:head:verb",
        "ne_list_synsem",
        "word, synsem:loc:cat:subcat:ne_list_synsem",
        "synsem:loc:cat:head:(noun;verb)",
    ] {
        let description = Description::parse(text).expect("parsed");
        let (found, ms) = time(|| description.mgsats(&signature));
        match found {
            Ok(found) => println!(
                "  {text:<46} {ms:>8.3} ms  {} satisfier(s), {} nodes",
                found.len(),
                found.first().map_or(0, |s| s.len())
            ),
            Err(e) => println!("  {text:<46} {ms:>8.3} ms  {e}"),
        }
    }

    // ---- scaling: disjoint copies of the signature ------------------------------------------
    println!("\nscaling (disjoint copies under one bot):");
    println!(
        "  {:>6} {:>8} | {:>10} {:>12} {:>11} {:>12} {:>10}",
        "copies", "sorts", "taxonomy", "pair loop", "unify table", "(rows)", "signature"
    );
    for copies in [1, 4, 16, 64] {
        let big = replicated(&read, copies);
        let (taxonomy, taxonomy_ms) = time(|| big.taxonomy().expect("bounded complete"));
        let sorts = taxonomy.len();
        // The pair loop is quadratic in the sorts: only while it is bearable.
        let loop_ms = (sorts <= 1_000).then(|| time(|| pair_loop(&big.edges)).1);
        let (table, table_ms) = time(|| taxonomy.unify_table().expect("table"));
        let (_, signature_ms) = time(|| {
            Signature::new(taxonomy.clone(), big.intro.iter().cloned()).expect("signature")
        });
        println!(
            "  {copies:>6} {sorts:>8} | {taxonomy_ms:>8.1}ms {:>12} {table_ms:>9.1}ms {:>12} {signature_ms:>8.1}ms",
            loop_ms.map_or("(skipped)".to_string(), |ms| format!("{ms:.1}ms")),
            table.height(),
        );
    }
}
