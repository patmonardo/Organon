//! Read a single RDF graph into the native Node and Link tables.
//! Sophia reads RDF terms. Organon owns graph identity, GQL execution and Path replay.

use super::kg::{KnowledgeGraph, KnowledgeGraphError};
use crate::collections::dataframe::{
    pl::{DataFrame, NamedFrom, Series},
    GDSDataFrame,
};
use indexmap::IndexSet;
use sophia_api::{
    parser::TripleParser,
    source::{StreamError, TripleSource},
    term::{FromTerm, SimpleTerm, Term},
    triple::Triple,
    version::Version,
};
use sophia_turtle::parser::{nt::NTriplesParser, turtle::TurtleParser, Error};
use std::io::BufRead;

#[derive(Debug, thiserror::Error)]
pub enum RdfImportError {
    #[error("invalid RDF: {0}")]
    Parse(#[from] Error),
    #[error("expected RDF 1.1 IRIs, blank nodes and literals")]
    UnsupportedTerm,
    #[error(transparent)]
    Graph(#[from] KnowledgeGraphError),
}

impl KnowledgeGraph {
    /// Read one N-Triples document. Node and Link IDs are local to this graph.
    /// Parsing is incremental, but the complete graph must fit in memory.
    pub fn from_ntriples(reader: impl BufRead) -> Result<Self, RdfImportError> {
        // Sophia 0.10 can index past EOF when a final object is missing.
        // Terminate the line so it reports a parse error for truncated input.
        import(
            NTriplesParser::new()
                .with_version(Version::Rdf11)
                .with_preserve_bn_labels(true)
                .parse(reader.chain(&b"\n"[..])),
        )
    }

    /// Read one Turtle document. Use an explicit base directive for relative IRIs.
    pub fn from_turtle(reader: impl BufRead) -> Result<Self, RdfImportError> {
        import(
            TurtleParser::new()
                .with_version(Version::Rdf11)
                .parse(reader.chain(&b"\n"[..])),
        )
    }
}

fn import(mut source: impl TripleSource<Error = Error>) -> Result<KnowledgeGraph, RdfImportError> {
    // Keep first-seen order for replay. Intern predicates separately so even a
    // predicate-only IRI need not become a disconnected Node.
    let mut terms = IndexSet::new();
    let mut predicates = IndexSet::new();
    let mut triples = IndexSet::new();
    source
        .try_for_each_triple(|t| {
            let s = terms.insert_full(SimpleTerm::from_term(t.s())).0;
            let iri = t
                .p()
                .iri()
                .ok_or(RdfImportError::UnsupportedTerm)?
                .to_string();
            let p = predicates.insert_full(iri).0;
            let o = terms.insert_full(SimpleTerm::from_term(t.o())).0;
            triples.insert((s, p, o));
            Ok(())
        })
        .map_err(|e| match e {
            StreamError::SourceError(err) => RdfImportError::Parse(err),
            StreamError::SinkError(err) => err,
        })?;

    let ids: Vec<_> = (0..terms.len()).map(|i| format!("n{i}")).collect();
    let mut labels = Vec::with_capacity(terms.len());
    let mut values = Vec::with_capacity(terms.len());
    let mut datatypes = Vec::with_capacity(terms.len());
    let mut languages = Vec::with_capacity(terms.len());
    for term in &terms {
        let (label, value): (_, &str) = match term {
            SimpleTerm::Iri(iri) => ("Iri", iri.as_str()),
            SimpleTerm::BlankNode(id) => ("BlankNode", id.as_str()),
            SimpleTerm::LiteralDatatype(text, _) | SimpleTerm::LiteralLanguage(text, _, None) => {
                ("Literal", text)
            }
            _ => return Err(RdfImportError::UnsupportedTerm),
        };
        labels.push(label);
        values.push(value);
        datatypes.push(term.datatype().map(|iri| iri.to_string()));
        languages.push(term.language_tag().map(|tag| tag.to_string()));
    }
    let nodes = DataFrame::new(
        terms.len(),
        vec![
            Series::new("id".into(), &ids).into(),
            Series::new("label".into(), labels).into(),
            Series::new("value".into(), values).into(),
            Series::new("datatype".into(), datatypes).into(),
            Series::new("language".into(), languages).into(),
        ],
    )
    .map_err(KnowledgeGraphError::from)?;
    drop(terms);

    let mut links = Vec::with_capacity(triples.len());
    let mut sources = Vec::with_capacity(triples.len());
    let mut targets = Vec::with_capacity(triples.len());
    let mut kinds = Vec::with_capacity(triples.len());
    for (i, (s, p, o)) in triples.into_iter().enumerate() {
        links.push(format!("l{i}"));
        sources.push(ids[s].as_str());
        targets.push(ids[o].as_str());
        kinds.push(predicates[p].as_str());
    }
    let edges = DataFrame::new(
        links.len(),
        vec![
            Series::new("id".into(), links).into(),
            Series::new("source".into(), sources).into(),
            Series::new("target".into(), targets).into(),
            Series::new("kind".into(), kinds).into(),
        ],
    )
    .map_err(KnowledgeGraphError::from)?;
    Ok(KnowledgeGraph::new(
        GDSDataFrame::new(nodes),
        GDSDataFrame::new(edges),
    )?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataset::base_frame::{
        api::{gql_col, matching, node, outgoing},
        statement::Statement,
        BaseFrame,
    };
    use crate::gql_return;

    #[test]
    fn rdf_terms_and_duplicate_statements() {
        let input = r#"
            <urn:s> <urn:p> <urn:x> .
            <urn:s> <urn:p> "urn:x" .
            <urn:s> <urn:p> "urn:x"^^<http://www.w3.org/2001/XMLSchema#string> .
            <urn:s> <urn:p> "urn:x"@fr .
            <urn:s> <urn:p> "urn:x"@FR .
            <urn:s> <urn:p> "urn:x"@en .
            <urn:s> <urn:p> "01"^^<http://www.w3.org/2001/XMLSchema#integer> .
            <urn:s> <urn:p> "1"^^<http://www.w3.org/2001/XMLSchema#integer> .
        "#;
        let graph = KnowledgeGraph::from_ntriples(input.as_bytes()).unwrap();
        assert_eq!(graph.nodes().row_count(), 7);
        assert_eq!(graph.links().row_count(), 6);
        let nodes = graph.nodes().dataframe();
        let column = |name: &str| nodes.column(name).unwrap().str().unwrap();
        assert_eq!(column("label").get(1), Some("Iri"));
        assert_eq!(column("label").get(2), Some("Literal"));
        assert_eq!(column("language").get(3), Some("fr"));
        assert_eq!(column("value").get(5), Some("01"));
        assert_eq!(
            column("datatype").get(5),
            Some("http://www.w3.org/2001/XMLSchema#integer")
        );
    }

    #[test]
    fn gql_preserves_blank_node_joins_and_full_predicate_iris() {
        let turtle = r#"
            @prefix bf: <http://id.loc.gov/ontologies/bibframe/> .
            <urn:hub> bf:contribution _:c .
            _:c bf:agent <urn:agent> ; <https://elsewhere.org/agent> <urn:other> .
        "#;
        let nt = r#"
            <urn:hub> <http://id.loc.gov/ontologies/bibframe/contribution> _:c .
            _:c <http://id.loc.gov/ontologies/bibframe/agent> <urn:agent> .
            _:c <https://elsewhere.org/agent> <urn:other> .
        "#;
        for graph in [
            KnowledgeGraph::from_turtle(turtle.as_bytes()).unwrap(),
            KnowledgeGraph::from_ntriples(nt.as_bytes()).unwrap(),
        ] {
            let query = gql_return!(matching(node("h"), [
                outgoing("r", node("c").with_label("BlankNode")).with_type("http://id.loc.gov/ontologies/bibframe/contribution"),
                outgoing("s", node("a")).with_type("http://id.loc.gov/ontologies/bibframe/agent"),
            ]); agent = gql_col("a", "value"));
            let base = BaseFrame::gql(&Statement::new(query, graph.sources()), None, None).unwrap();
            assert_eq!(base.row_count(), 1);
            let result = base.dataframe().dataframe().column("agent").unwrap();
            assert_eq!(result.str().unwrap().get(0), Some("urn:agent"));
            assert_eq!(
                base.path().collect().unwrap().fingerprint(),
                base.node().fingerprint()
            );
        }
    }

    #[test]
    fn empty_graph_is_valid_but_parse_errors_never_return_a_prefix() {
        let empty = KnowledgeGraph::from_ntriples(&b"# no statements\n"[..]).unwrap();
        assert_eq!(empty.nodes().row_count(), 0);
        assert_eq!(empty.links().row_count(), 0);
        let good = b"<urn:a> <urn:p> <urn:b> .";
        assert_eq!(
            KnowledgeGraph::from_ntriples(&good[..])
                .unwrap()
                .links()
                .row_count(),
            1
        );
        let bad = b"<urn:a> <urn:p> <urn:b> .\n<urn:a> <urn:p> ";
        assert!(matches!(
            KnowledgeGraph::from_ntriples(&bad[..]),
            Err(RdfImportError::Parse(_))
        ));
        assert!(matches!(
            KnowledgeGraph::from_turtle(&bad[..]),
            Err(RdfImportError::Parse(_))
        ));
    }
}
