//! An inline graph match shares DataFrame inputs and results. Only the
//! bounded pattern below can reach the BaseFrame runner.
use super::dataframe::{identifier, inline_frame, table, InputColumn};
use crate::collections::dataframe::{
    lit,
    pl::{DataType, NULL},
    GDSDataFrame, GDSExpr,
};
use crate::collections::dataset::{
    base_frame::{
        compute::Runner,
        gql_ir::{BindingKind, ExpressionItem, NodePattern, OrderItem, Property, Reducer},
        kg::KnowledgeGraph,
        statement::Statement,
    },
    dsl::functions::graph::{gql_col, gql_var, incoming, matching, node, outgoing},
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{collections::HashMap, error::Error};

// Inline transport limits. The general Statement runner is independent of this policy.
const MAX_HOPS: usize = 8;
const MAX_ROWS: usize = 1_000;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Program {
    nodes: Vec<InputColumn>,
    links: Vec<InputColumn>,
    path: Path,
    returns: Vec<Projection>,
    #[serde(default)]
    distinct: bool,
    #[serde(rename = "orderBy")]
    order_by: Option<Vec<SortKey>>,
    limit: Option<u32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SortKey {
    key: SortField,
    descending: bool,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum SortField {
    Alias(String),
    Property(Field),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Path {
    start: Node,
    links: Vec<Hop>,
    #[serde(default, rename = "where")]
    predicates: Vec<Comparison>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Field {
    variable: String,
    property: String,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Operand {
    Field(Field),
    Scalar(Value),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Comparison {
    left: Field,
    op: String,
    right: Operand,
}

impl Comparison {
    fn lower(self, dtype: &impl Fn(&str, &str) -> Result<DataType>) -> Result<GDSExpr> {
        let field = |f: Field| -> Result<_> {
            let ty = dtype(&f.variable, &f.property)?;
            Ok((gql_col(&f.variable, &f.property), ty))
        };
        let (left, ty) = field(self.left)?;
        let equality = matches!(self.op.as_str(), "=" | "<>");
        if !equality && !ty.is_numeric() {
            return Err("Ordered WHERE comparisons require numbers".into());
        }
        let right = match self.right {
            Operand::Field(f) => {
                let (value, other) = field(f)?;
                if ty != other && !(ty.is_numeric() && other.is_numeric()) {
                    return Err("Incompatible WHERE properties".into());
                }
                value
            }
            Operand::Scalar(Value::Null) if equality => lit(NULL),
            Operand::Scalar(Value::String(s))
                if ty == DataType::String && s.encode_utf16().count() <= 256 =>
            {
                lit(s)
            }
            Operand::Scalar(Value::Bool(b)) if ty == DataType::Boolean => lit(b),
            Operand::Scalar(Value::Number(n)) if ty.is_numeric() => {
                lit(n.as_f64().ok_or("Expected a number")?)
            }
            _ => return Err("Incompatible WHERE literal".into()),
        };
        // Inline i64 values are safe JS integers. Compare numeric pairs in the
        // same domain as the Agent, including fractional thresholds on counts.
        let (left, right) = if ty.is_numeric() {
            (left.cast(DataType::Float64), right.cast(DataType::Float64))
        } else {
            (left, right)
        };
        Ok(match self.op.as_str() {
            "=" => left.eq_missing(right),
            "<>" => left.eq_missing(right).not(),
            ">" => left.gt(right),
            ">=" => left.gt_eq(right),
            "<" => left.lt(right),
            "<=" => left.lt_eq(right),
            _ => return Err("Unknown WHERE operator".into()),
        })
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Node {
    variable: String,
    label: Option<String>,
    identity: Option<String>,
    #[serde(default)]
    properties: Vec<Constraint>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Constraint {
    name: String,
    value: Value,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Direction {
    Incoming,
    Outgoing,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Hop {
    variable: String,
    direction: Direction,
    kind: Option<String>,
    target: Node,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "lowercase")]
enum Aggregate {
    Count,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Projection {
    variable: String,
    property: String,
    alias: String,
    aggregate: Option<Aggregate>,
}

impl Node {
    fn lower(self, nodes: &GDSDataFrame) -> Result<NodePattern> {
        if !identifier(&self.variable) {
            return Err("Invalid Node variable".into());
        }
        let mut pattern = node(self.variable);
        if let Some(label) = self.label {
            if !identifier(&label) {
                return Err("Invalid Node label".into());
            }
            pattern = pattern.with_label(label);
        }
        if let Some(id) = self.identity {
            if id.is_empty() || id.encode_utf16().count() > 256 {
                return Err("Invalid Node identity".into());
            }
            pattern = pattern.with_identity(lit(id));
        }
        for Constraint { name, value } in self.properties {
            if !identifier(&name) || name == "id" || pattern.property(&name).is_some() {
                return Err(format!("Invalid or duplicate Node property '{name}'").into());
            }
            let column = nodes.get_column(&name)?;
            let literal = match (column.dtype(), value) {
                (_, Value::Null) => lit(NULL),
                (DataType::String, Value::String(s)) if s.encode_utf16().count() <= 256 => lit(s),
                (DataType::Boolean, Value::Bool(b)) => lit(b),
                (DataType::Int64, Value::Number(n)) => {
                    let v = n.as_f64().ok_or("Expected a number")?;
                    if v.fract() != 0.0 || v.abs() > 9_007_199_254_740_991.0 {
                        return Err(format!("Expected a safe integer for '{name}'").into());
                    }
                    lit(v as i64).cast(DataType::Int64)
                }
                (DataType::Float64, Value::Number(n)) => {
                    lit(n.as_f64().ok_or("Expected a number")?)
                }
                _ => return Err(format!("Invalid value for Node property '{name}'").into()),
            };
            pattern.set_property(name, literal);
        }
        Ok(pattern)
    }
}

fn required(frame: &GDSDataFrame, names: &[&str]) -> Result<()> {
    for name in names {
        let column = frame.get_column(name)?;
        if column.str()?.iter().any(|v| v.is_none_or(str::is_empty)) {
            return Err(format!("Expected nonempty strings in {name}").into());
        }
    }
    Ok(())
}

pub(super) fn collect(program: Program) -> Result<Value> {
    let Program {
        nodes,
        links,
        path,
        returns,
        distinct,
        order_by,
        limit,
    } = program;
    if path.links.len() > MAX_HOPS || !(1..=32).contains(&returns.len()) {
        return Err(format!("Expected at most {MAX_HOPS} hops and 1–32 projected fields").into());
    }
    let nodes = inline_frame(nodes)?;
    let links = if links.is_empty() {
        KnowledgeGraph::empty()?.links().clone()
    } else {
        inline_frame(links)?
    };
    if !path.links.is_empty() && links.row_count() == 0 {
        return Err("A walk needs Links".into());
    }
    required(&nodes, &["id", "label"])?;
    required(&links, &["id", "source", "target", "kind"])?;
    let graph = KnowledgeGraph::new(nodes, links)?;
    let mut variables = HashMap::from([(path.start.variable.clone(), BindingKind::Node)]);
    let mut hops = Vec::new();
    for hop in path.links {
        if !identifier(&hop.variable)
            || variables
                .insert(hop.variable.clone(), BindingKind::Link)
                .is_some()
        {
            return Err("Expected a fresh Link variable".into());
        }
        if let Some(BindingKind::Link) =
            variables.insert(hop.target.variable.clone(), BindingKind::Node)
        {
            return Err("Node and Link variables cannot overlap".into());
        }
        let target = hop.target.lower(graph.nodes())?;
        let mut pattern = match hop.direction {
            Direction::Incoming => incoming(hop.variable, target),
            Direction::Outgoing => outgoing(hop.variable, target),
        };
        if let Some(kind) = hop.kind {
            if !identifier(&kind) {
                return Err("Invalid Link type".into());
            }
            pattern = pattern.with_type(kind);
        }
        hops.push(pattern);
    }
    let dtype = |variable: &str, property: &str| -> Result<DataType> {
        let source = match variables.get(variable) {
            Some(BindingKind::Node) => graph.nodes(),
            Some(BindingKind::Link) => graph.links(),
            _ => return Err("Unknown graph variable".into()),
        };
        if !identifier(property) {
            return Err("Invalid graph property".into());
        }
        Ok(source.get_column(property)?.dtype().clone())
    };
    if path.predicates.len() > 8 {
        return Err("Expected at most 8 WHERE comparisons".into());
    }
    let mut aliases = std::collections::HashSet::new();
    for item in &returns {
        dtype(&item.variable, &item.property)?;
        if !identifier(&item.alias) || !aliases.insert(item.alias.clone()) {
            return Err("Invalid or duplicate output alias".into());
        }
    }
    let counting = returns.iter().any(|p| p.aggregate.is_some());
    if counting && (distinct || returns.iter().all(|p| p.aggregate.is_some())) {
        return Err("COUNT requires a grouping key and cannot use RETURN DISTINCT".into());
    }
    let mut order = Vec::new();
    if let Some(keys) = order_by {
        if !(1..=32).contains(&keys.len()) {
            return Err("Expected 1–32 ORDER BY keys".into());
        }
        for SortKey { key, descending } in keys {
            let value = match key {
                SortField::Alias(alias) => {
                    if !aliases.contains(&alias) {
                        return Err(format!("Unknown ORDER BY alias '{alias}'").into());
                    }
                    gql_var(&alias)
                }
                SortField::Property(_) if counting => {
                    return Err("ORDER BY after grouped WITH requires an alias".into());
                }
                SortField::Property(f) if distinct => {
                    let item = returns
                        .iter()
                        .find(|p| p.variable == f.variable && p.property == f.property)
                        .ok_or("ORDER BY after DISTINCT requires a projected key")?;
                    gql_var(&item.alias)
                }
                SortField::Property(f) => {
                    dtype(&f.variable, &f.property)?;
                    gql_col(&f.variable, &f.property)
                }
            };
            order.push(if descending {
                OrderItem::desc(value)
            } else {
                OrderItem::asc(value)
            });
        }
    }
    let start = path.start.lower(graph.nodes())?;
    // A single directed hop over unique Nodes cannot outgrow the Link table.
    if hops.len() > 1 {
        graph.check_match_expansion(&start, &hops, MAX_ROWS)?;
    }
    // A cross-binding predicate is checked on matched rows. It cannot
    // justify admitting an otherwise over-budget intermediate join.
    let mut query = matching(start, hops);
    for comparison in path.predicates {
        query = query.where_expr(comparison.lower(&dtype)?);
    }
    query = if counting {
        let mut keys = Vec::new();
        let mut aggregates = Vec::new();
        let mut output = Vec::new();
        for p in returns {
            let input = gql_col(&p.variable, &p.property);
            let scalar = gql_var(&p.alias);
            let value = match p.aggregate {
                Some(Aggregate::Count) => {
                    aggregates.push(Reducer::Count.of(input, &p.alias));
                    // The inline table contract represents integers as i64.
                    scalar.cast(DataType::Int64)
                }
                None => {
                    keys.push(ExpressionItem::new(input, &p.alias));
                    scalar
                }
            };
            output.push(ExpressionItem::new(value, p.alias));
        }
        query
            .with_aggregates(keys, aggregates)
            .returning_exprs(output)
    } else if distinct {
        query.returning_distinct(
            returns
                .into_iter()
                .map(|p| ExpressionItem::new(gql_col(&p.variable, &p.property), p.alias)),
        )
    } else {
        query.returning(
            returns
                .into_iter()
                .map(|p| Property::new(p.variable, p.property).alias(p.alias)),
        )
    };
    if !order.is_empty() {
        query = query.order_by(order);
    }
    if let Some(n) = limit {
        query = query.limit(n);
    }
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    runner.run()?;
    let base = runner.base().ok_or("Missing BaseFrame")?;
    if base.row_count() > MAX_ROWS || runner.provenance().len() != base.row_count() {
        return Err("Unexpected BaseFrame cardinality".into());
    }
    let grouped = distinct || counting;
    let mut bindings = Vec::new();
    for group in runner.provenance() {
        // A group owns all contributing walks, including parallel
        // Links. Never combine unrelated identities from the group summary.
        let mut paths = Vec::new();
        for segment in group.rows() {
            let mut row = serde_json::Map::new();
            for variable in variables.keys() {
                let id = segment
                    .binding(variable)
                    .and_then(|binding| binding.id.as_ref())
                    .ok_or("Missing graph identity")?;
                row.insert(variable.clone(), json!(id));
            }
            paths.push(Value::Object(row));
        }
        if paths.is_empty() || (!grouped && paths.len() != 1) {
            return Err("Unexpected number of paths for projected row".into());
        }
        bindings.push(if grouped {
            Value::Array(paths)
        } else {
            paths.remove(0)
        });
    }
    let frame = table(
        base.dataframe(),
        base.plan().explain(false)?,
        base.plan().explain(true)?,
    )?;
    Ok(json!({"table":frame, "bindings":bindings}))
}
