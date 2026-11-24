//! Fixed-hop directed MATCH lowered to Polars joins, predicates and projection.
//! This initial table convention uses a scalar node `label` and Link `kind`.
//! It is a deliberately small internal operation, not full Cypher/GQL semantics.

use std::collections::HashMap;

use super::bindings::BindingFrames;
use super::gql_ir::{AstNode, LinkPattern, MatchQuery, NodePattern};
use super::graph_source::GraphSources;
use super::kg::KnowledgeGraph;
use super::source_provider::SourceArguments;
use crate::collections::dataframe::pl::{JoinArgs, JoinCoalesce, PolarsError};
use crate::collections::dataframe::{col, GDSExpr, GDSLazyFrame, JoinType};

#[derive(Debug, thiserror::Error)]
pub enum MatchError {
    #[error("invalid MATCH: {0}")]
    Invalid(String),
    #[error(transparent)]
    DataFrame(#[from] PolarsError),
}

fn field(prefix: &str, name: &str) -> String {
    format!("{prefix}_{name}")
}

fn renamed(mut source: GDSLazyFrame, prefix: &str) -> Result<GDSLazyFrame, MatchError> {
    let names = source.columns()?;
    Ok(source.select_exprs(
        names
            .iter()
            .map(|name| col(name).alias(field(prefix, name)))
            .collect(),
    ))
}

fn node_frame(
    graph: &GraphSources,
    node: &NodePattern,
    prefix: &str,
) -> Result<GDSLazyFrame, MatchError> {
    renamed(graph.nodes.clone().matching(node)?.scan(), prefix)
}

fn join(
    left: GDSLazyFrame,
    right: GDSLazyFrame,
    left_key: String,
    right_key: String,
) -> GDSLazyFrame {
    let mut args = JoinArgs::new(JoinType::Inner);
    args.coalesce = JoinCoalesce::KeepColumns;
    left.join(right, vec![col(&left_key)], vec![col(&right_key)], args)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BindingKind {
    Node,
    Link,
    Record,
}

struct BoundFrame {
    frame: GDSLazyFrame,
    bindings: HashMap<String, (String, BindingKind)>,
}

impl MatchQuery {
    /// Prepare a lazy result over graph tables, validating the resulting schema
    /// without collecting rows. Each match retains its multiplicity. A Link
    /// cannot occur twice in this pattern; nodes may repeat, including a
    /// repeated variable, which imposes identity equality.
    ///
    /// Properties are table columns. Missing columns are errors in this subset.
    pub fn lower(&self, graph: &KnowledgeGraph) -> Result<GDSLazyFrame, MatchError> {
        self.lower_sources(&graph.sources())
    }

    /// Lower directly over deferred sources; identity integrity is the producer's contract.
    pub fn lower_sources(&self, sources: &GraphSources) -> Result<GDSLazyFrame, MatchError> {
        AstNode::from(self.clone()).lower_sources(sources)
    }
}

fn lower_pattern(
    graph: &GraphSources,
    start: &NodePattern,
    links: &[LinkPattern],
) -> Result<BoundFrame, MatchError> {
    let mut bindings = HashMap::new();
    bindings.insert(start.variable.clone(), ("n0".to_owned(), BindingKind::Node));
    let mut frame = node_frame(graph, start, "n0")?;
    for (i, link) in links.iter().enumerate() {
        let lp = format!("l{i}");
        let np = format!("n{}", i + 1);
        if let Some(variable) = &link.variable {
            if bindings
                .insert(variable.clone(), (lp.clone(), BindingKind::Link))
                .is_some()
            {
                return Err(MatchError::Invalid(format!(
                    "repeated or conflicting Link variable `{variable}`"
                )));
            }
        }
        let mut source = graph.links.clone();
        if let Some(kind) = &link.label {
            source = source.of_types(&[kind.as_str()]);
        }
        let links = renamed(source.scan(), &lp)?;
        frame = join(
            frame,
            links,
            field(&format!("n{i}"), "id"),
            field(&lp, link.direction.anchor_column()),
        );
        for previous in 0..i {
            frame = frame
                .filter(col(&field(&lp, "id")).neq(col(&field(&format!("l{previous}"), "id"))));
        }
        frame = join(
            frame,
            node_frame(graph, &link.target, &np)?,
            field(&lp, link.direction.next_column()),
            field(&np, "id"),
        );
        if let Some((old, is_node)) = bindings.get(&link.target.variable) {
            if *is_node != BindingKind::Node {
                return Err(MatchError::Invalid(format!(
                    "node variable `{}` names a Link",
                    link.target.variable
                )));
            }
            frame = frame.filter(col(&field(old, "id")).eq(col(&field(&np, "id"))));
        } else {
            bindings.insert(link.target.variable.clone(), (np, BindingKind::Node));
        }
    }
    Ok(BoundFrame { frame, bindings })
}

impl BoundFrame {
    fn expression(
        &self,
        expression: &GDSExpr,
        args: Option<&SourceArguments>,
    ) -> Result<GDSExpr, MatchError> {
        super::gql_expression::lower(
            expression,
            |variable, name| {
                let (prefix, _) = self.binding(variable)?;
                Ok(field(prefix, name))
            },
            args,
        )
    }

    fn return_expressions(
        self,
        columns: &[super::gql_ir::ExpressionItem],
        args: Option<&SourceArguments>,
    ) -> Result<GDSLazyFrame, MatchError> {
        let mut aliases = std::collections::HashSet::new();
        if columns.is_empty() {
            return Err(MatchError::Invalid(
                "RETURN needs at least one expression".into(),
            ));
        }
        let mut expressions = Vec::with_capacity(columns.len());
        let mut projected = Vec::with_capacity(columns.len());
        for column in columns {
            if column.alias.is_empty() || !aliases.insert(&column.alias) {
                return Err(MatchError::Invalid(
                    "RETURN aliases must be nonempty and unique".into(),
                ));
            }
            expressions.push(
                self.expression(&column.expression, args)?
                    .alias(&column.alias),
            );
            projected.push(col(&column.alias));
        }
        // with_columns broadcasts constants over the matched rows, including
        // an empty match. A bare select(literal) would invent a single row.
        let mut result = self
            .frame
            .with_columns_exprs(expressions)
            .select_exprs(projected);
        result.collect_schema()?;
        Ok(result)
    }

    fn binding(&self, variable: &str) -> Result<&(String, BindingKind), MatchError> {
        self.bindings
            .get(variable)
            .ok_or_else(|| MatchError::Invalid(format!("unbound variable `{variable}`")))
    }

    fn project(self, property: &super::gql_ir::Property) -> Result<GDSLazyFrame, MatchError> {
        self.return_columns(&[super::gql_ir::ReturnItem {
            property: property.clone(),
            alias: format!("{}.{}", property.variable, property.name),
        }])
    }
    fn return_columns(
        self,
        columns: &[super::gql_ir::ReturnItem],
    ) -> Result<GDSLazyFrame, MatchError> {
        let mut aliases = std::collections::HashSet::new();
        if columns.is_empty() {
            return Err(MatchError::Invalid(
                "RETURN needs at least one column".into(),
            ));
        }
        let mut expressions = Vec::with_capacity(columns.len());
        for column in columns {
            if column.alias.is_empty() || !aliases.insert(&column.alias) {
                return Err(MatchError::Invalid(
                    "RETURN aliases must be nonempty and unique".into(),
                ));
            }
            let (prefix, _) = self.binding(&column.property.variable)?;
            expressions.push(col(&field(prefix, &column.property.name)).alias(&column.alias));
        }
        let mut result = self.frame.select_exprs(expressions);
        result.collect_schema()?;
        Ok(result)
    }
}

impl AstNode {
    /// Lower a result projection over the supported internal graph operations.
    pub fn lower(&self, graph: &KnowledgeGraph) -> Result<GDSLazyFrame, MatchError> {
        self.lower_sources(&graph.sources())
    }

    /// Lower against one graph's lazy Node and Link definitions without collecting.
    pub fn lower_sources(&self, sources: &GraphSources) -> Result<GDSLazyFrame, MatchError> {
        crate::collections::dataset::link::component::Link::match_pattern(self, sources)
            .map(|link| link.into_lazyframe())
    }

    fn lower_bindings(
        &self,
        graph: &GraphSources,
        args: Option<&SourceArguments>,
        records: Option<&BindingFrames>,
    ) -> Result<BoundFrame, MatchError> {
        match self {
            Self::LoadBinding { name, variable } => {
                if variable.is_empty() {
                    return Err(MatchError::Invalid(
                        "LOAD requires a named row variable".into(),
                    ));
                }
                let frame = records
                    .and_then(|records| records.get(name))
                    .ok_or_else(|| {
                        MatchError::Invalid(format!("Binding '{name}' is not defined as records"))
                    })?;
                let prefix = "load".to_owned();
                Ok(BoundFrame {
                    frame: renamed(frame.lazy(), &prefix)?,
                    bindings: HashMap::from([(variable.clone(), (prefix, BindingKind::Record))]),
                })
            }
            Self::Match { start, links } => lower_pattern(graph, start, links),
            Self::OptionalLink {
                input,
                source,
                target,
                variable,
                kind,
            } => {
                let mut bound = input.lower_bindings(graph, args, records)?;
                if bound.bindings.contains_key(variable) {
                    return Err(MatchError::Invalid(format!(
                        "optional Link variable `{variable}` must be fresh"
                    )));
                }
                let (left, left_is_node) = bound.binding(source)?;
                let (right, right_is_node) = bound.binding(target)?;
                if *left_is_node != BindingKind::Node || *right_is_node != BindingKind::Node {
                    return Err(MatchError::Invalid(
                        "optional endpoints must name nodes".into(),
                    ));
                }
                let left_keys = vec![col(&field(left, "id")), col(&field(right, "id"))];
                let prefix = format!("o{}", bound.bindings.len());
                let mut source = graph.links.clone();
                if let Some(kind) = kind {
                    source = source.of_types(&[kind.as_str()]);
                }
                let candidates = renamed(source.scan(), &prefix)?;
                // Filter the candidates before the left join: a miss null-extends
                // the fresh binding while preserving every input row and binding.
                let mut args = JoinArgs::new(JoinType::Left);
                args.coalesce = JoinCoalesce::KeepColumns;
                bound.frame = bound.frame.join(
                    candidates,
                    left_keys,
                    vec![
                        col(&field(&prefix, "source")),
                        col(&field(&prefix, "target")),
                    ],
                    args,
                );
                bound
                    .bindings
                    .insert(variable.clone(), (prefix, BindingKind::Link));
                Ok(bound)
            }
            Self::IsNull {
                input,
                variable,
                negated,
            } => {
                let mut bound = input.lower_bindings(graph, args, records)?;
                let (prefix, kind) = bound.binding(variable)?;
                if *kind == BindingKind::Record {
                    return Err(MatchError::Invalid(
                        "binding IS NULL currently requires a graph entity".into(),
                    ));
                }
                let id = col(&field(prefix, "id"));
                let predicate = if *negated {
                    id.is_not_null()
                } else {
                    id.is_null()
                };
                bound.frame = bound.frame.filter(predicate);
                Ok(bound)
            }
            Self::ArgumentEquals {
                input,
                property,
                argument,
            } => {
                let mut bound = input.lower_bindings(graph, args, records)?;
                let value = args.and_then(|args| args.get(argument)).ok_or_else(|| {
                    MatchError::Invalid(format!("missing statement argument `{argument}`"))
                })?;
                let (prefix, _) = bound.binding(&property.variable)?;
                let name = field(prefix, &property.name);
                let predicate = crate::collections::dataset::node::object::property_equality(
                    &mut bound.frame,
                    &name,
                    &value.expression(),
                )?;
                bound.frame = bound.frame.filter(predicate);
                Ok(bound)
            }
            Self::Where { input, predicate } => {
                let mut bound = input.lower_bindings(graph, args, records)?;
                let predicate = bound.expression(predicate, args)?;
                let schema = bound
                    .frame
                    .clone()
                    .select_exprs(vec![predicate.clone().alias("__predicate")])
                    .collect_schema()?;
                if schema.get("__predicate")
                    != Some(&crate::collections::dataframe::pl::DataType::Boolean)
                {
                    return Err(MatchError::Invalid(
                        "WHERE requires a Boolean expression".into(),
                    ));
                }
                bound.frame = bound.frame.filter(predicate);
                Ok(bound)
            }
            Self::Project { .. } | Self::Return { .. } | Self::ReturnExpressions { .. } => Err(
                MatchError::Invalid("projection must be the final operation".into()),
            ),
        }
    }
}

/// The lowering implementation called by the Link Component. The public
/// execution path is Link -> Path -> Node, assembled by BaseFrame.
pub(crate) fn lower_query(
    tree: &AstNode,
    sources: &GraphSources,
) -> Result<GDSLazyFrame, MatchError> {
    lower_query_with_args(tree, sources, None)
}

pub(crate) fn lower_query_with_args(
    tree: &AstNode,
    sources: &GraphSources,
    args: Option<&SourceArguments>,
) -> Result<GDSLazyFrame, MatchError> {
    lower_query_with_bindings(tree, sources, args, None)
}

pub(crate) fn lower_query_with_bindings(
    tree: &AstNode,
    sources: &GraphSources,
    args: Option<&SourceArguments>,
    records: Option<&BindingFrames>,
) -> Result<GDSLazyFrame, MatchError> {
    match tree {
        AstNode::Project { input, property } => input
            .lower_bindings(sources, args, records)?
            .project(property),
        AstNode::Return { input, columns } => input
            .lower_bindings(sources, args, records)?
            .return_columns(columns),
        AstNode::ReturnExpressions { input, columns } => input
            .lower_bindings(sources, args, records)?
            .return_expressions(columns, args),
        _ => Err(MatchError::Invalid(
            "a result projection is required".into(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::pl::{DataFrame, NamedFrom, Series};
    use crate::collections::dataframe::GDSDataFrame;
    use crate::collections::graphframe::gql::parse_match;

    fn table(columns: Vec<(&str, Vec<&str>)>) -> GDSDataFrame {
        GDSDataFrame::new(
            DataFrame::new(
                columns[0].1.len(),
                columns
                    .into_iter()
                    .map(|(name, values)| Series::new(name.into(), values).into())
                    .collect(),
            )
            .unwrap(),
        )
    }

    fn names(graph: &KnowledgeGraph, query: &str) -> Vec<String> {
        let tree = AstNode::from(parse_match(query).unwrap());
        let lazy = tree.lower(graph).unwrap();
        assert!(lazy.plan().kinds().contains(&"Join"));
        let result = lazy.collect().unwrap();
        let mut values: Vec<_> = result.columns()[0]
            .str()
            .unwrap()
            .into_iter()
            .map(|name| name.unwrap().to_owned())
            .collect();
        values.sort();
        values
    }

    fn optional(input: AstNode, source: &str, target: &str, kind: Option<&str>) -> AstNode {
        AstNode::OptionalLink {
            input: Box::new(input),
            source: source.into(),
            target: target.into(),
            variable: "r".into(),
            kind: kind.map(str::to_owned),
        }
    }

    fn null_test(input: AstNode, negated: bool) -> AstNode {
        AstNode::IsNull {
            input: Box::new(input),
            variable: "r".into(),
            negated,
        }
    }

    fn project(input: AstNode, variable: &str, name: &str) -> AstNode {
        AstNode::Project {
            input: Box::new(input),
            property: super::super::gql_ir::Property {
                variable: variable.into(),
                name: name.into(),
            },
        }
    }

    fn values(graph: &KnowledgeGraph, tree: AstNode) -> Vec<Option<String>> {
        let result = tree.lower(graph).unwrap().collect().unwrap();
        let mut values: Vec<_> = result.columns()[0]
            .str()
            .unwrap()
            .into_iter()
            .map(|value| value.map(str::to_owned))
            .collect();
        values.sort();
        values
    }

    #[test]
    fn triadic_selection_lowers_into_polars_and_preserves_source_tables() {
        // Binary-tree-1 graph supplied alongside the openCypher scenario.
        let graph = KnowledgeGraph::new(
            table(vec![
                (
                    "id",
                    vec![
                        "a", "b1", "b2", "b3", "b4", "c11", "c12", "c21", "c22", "c31", "c32",
                        "c41", "c42",
                    ],
                ),
                (
                    "label",
                    vec![
                        "A", "X", "X", "X", "X", "X", "X", "X", "X", "X", "X", "X", "X",
                    ],
                ),
                (
                    "name",
                    vec![
                        "a", "b1", "b2", "b3", "b4", "c11", "c12", "c21", "c22", "c31", "c32",
                        "c41", "c42",
                    ],
                ),
            ]),
            table(vec![
                (
                    "id",
                    vec![
                        "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14",
                        "15", "16",
                    ],
                ),
                (
                    "source",
                    vec![
                        "a", "a", "a", "a", "b1", "b1", "b2", "b2", "b3", "b3", "b4", "b4", "b1",
                        "b2", "b3", "b4",
                    ],
                ),
                (
                    "target",
                    vec![
                        "b1", "b2", "b3", "b4", "c11", "c12", "c21", "c22", "c31", "c32", "c41",
                        "c42", "b2", "b3", "b4", "b1",
                    ],
                ),
                (
                    "kind",
                    vec![
                        "KNOWS", "KNOWS", "FOLLOWS", "FOLLOWS", "FRIEND", "FRIEND", "FRIEND",
                        "FRIEND", "FRIEND", "FRIEND", "FRIEND", "FRIEND", "FRIEND", "FRIEND",
                        "FRIEND", "FRIEND",
                    ],
                ),
            ]),
        )
        .unwrap();
        let before = (graph.nodes().fingerprint(), graph.links().fingerprint());
        let q = parse_match("MATCH (a:A)-[:KNOWS]->(b)-->(c) RETURN c.name").unwrap();
        let matched = AstNode::Match {
            start: q.start,
            links: q.links,
        };
        let opt = optional(matched, "a", "c", Some("KNOWS"));
        // openCypher TriadicSelection1 scenario 2; the optional binding is
        // a separate clause, so it may reuse a Link from the earlier MATCH.
        assert_eq!(
            values(&graph, project(null_test(opt.clone(), false), "c", "name")),
            ["b3", "c11", "c12", "c21", "c22"].map(|v| Some(v.to_owned()))
        );
        assert_eq!(
            values(&graph, project(null_test(opt, true), "c", "name")),
            [Some("b2".to_owned())]
        );
        assert_eq!(
            names(&graph, "MATCH (a:A)-[:KNOWS]->(b)-->(c) RETURN c.name"),
            ["b2", "b3", "c11", "c12", "c21", "c22"]
        );
        assert_eq!(
            before,
            (graph.nodes().fingerprint(), graph.links().fingerprint())
        );
    }

    #[test]
    fn optional_preserves_input_multiplicity_and_null_extends_only_the_new_binding() {
        let graph = KnowledgeGraph::new(
            table(vec![
                ("id", vec!["a", "b1", "b2", "c"]),
                ("name", vec!["Ada", "B1", "B2", "Cat"]),
            ]),
            table(vec![
                ("id", vec!["ab1", "ab2", "b1c", "b2c", "ac1", "ac2"]),
                ("source", vec!["a", "a", "b1", "b2", "a", "a"]),
                ("target", vec!["b1", "b2", "c", "c", "c", "c"]),
                (
                    "kind",
                    vec!["FIRST", "FIRST", "SECOND", "SECOND", "OPT", "OPT"],
                ),
            ]),
        )
        .unwrap();
        let q = parse_match("MATCH (a)-[:FIRST]->(b)-[:SECOND]->(c) RETURN c.name").unwrap();
        let matched = AstNode::Match {
            start: q.start,
            links: q.links,
        };
        let hit = optional(matched.clone(), "a", "c", Some("OPT"));
        assert_eq!(
            values(&graph, project(hit, "r", "id")),
            ["ac1", "ac1", "ac2", "ac2"].map(|v| Some(v.to_owned()))
        );
        let miss = optional(matched.clone(), "a", "c", Some("MISSING"));
        assert_eq!(
            values(&graph, project(miss.clone(), "r", "id")),
            [None, None]
        );
        assert_eq!(
            values(&graph, project(miss, "c", "name")),
            [Some("Cat".into()), Some("Cat".into())]
        );
        let reverse = optional(matched.clone(), "c", "a", None);
        assert_eq!(values(&graph, project(reverse, "r", "id")), [None, None]);
        let invalid = optional(matched, "unknown", "c", None);
        assert!(matches!(
            project(invalid, "r", "id").lower(&graph),
            Err(MatchError::Invalid(_))
        ));
    }

    #[test]
    fn match_retains_parallel_links_and_node_reuse_but_refuses_link_reuse() {
        let graph = KnowledgeGraph::new(
            table(vec![("id", vec!["a", "b"]), ("name", vec!["Ada", "Ben"])]),
            table(vec![
                ("id", vec!["ab1", "ab2", "ba", "aa"]),
                ("source", vec!["a", "a", "b", "a"]),
                ("target", vec!["b", "b", "a", "a"]),
            ]),
        )
        .unwrap();
        // A self-link cannot be used twice; each ab Link can pair with ba.
        assert_eq!(
            names(&graph, "MATCH (a)-->(b)-->(a) RETURN a.name"),
            ["Ada", "Ada", "Ben", "Ben"]
        );
        assert_eq!(
            names(&graph, "MATCH (a)-[r]->(b) RETURN r.id"),
            ["aa", "ab1", "ab2", "ba"]
        );
        let bad = parse_match("MATCH (a)-[r]->(b)-[r]->(c) RETURN c.name").unwrap();
        assert!(matches!(bad.lower(&graph), Err(MatchError::Invalid(_))));
        let missing = parse_match("MATCH (a)-->(b) RETURN b.missing").unwrap();
        assert!(matches!(
            missing.lower(&graph),
            Err(MatchError::DataFrame(_))
        ));
    }
}
