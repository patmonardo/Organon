//! Kernel WHERE for live MATCH and shared Statement scans. Inspired by FlowQuery parsing/operations/match.ts.
//! Provider terms can only narrow candidates. Polars decides satisfaction.
use super::{
    data_resolver::arguments::{finite_value, literal_value},
    gql_expression::{lower_row, ExpressionInputs},
    gql_ir::{AstNode, BindingKind, EntityField, LinkPattern, NodePattern},
    gql_match::MatchError,
    graph_source::NodeSource,
    source_provider::{
        EndpointSide, PredicateOperator, SourceArguments, SourcePredicate, SourceResult,
        SourceValue,
    },
};
use crate::collections::dataframe::{
    col,
    pl::{
        AnyValue, Column, DataFrame, FunctionExpr, IdxSize, ListFunction, LiteralValue, Operator,
        PolarsError, PolarsResult, Scalar, StringFunction,
    },
    row_functions, GDSDataFrame, GDSExpr,
};
use crate::collections::dataset::path::match_operation::{MatchBinding, MatchRow};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) struct RowPredicate {
    expression: GDSExpr,
    fields: BTreeSet<(String, String)>,
    entities: BTreeSet<(String, EntityField)>,
    identity_pairs: Vec<(String, String)>,
}

impl RowPredicate {
    pub(crate) fn prepare(
        expression: &GDSExpr,
        args: Option<&SourceArguments>,
        allowed: impl Fn(&str) -> bool,
    ) -> PolarsResult<Self> {
        Self::with_inputs(
            expression,
            ExpressionInputs {
                args,
                ..Default::default()
            },
            allowed,
        )
    }

    fn with_inputs(
        expression: &GDSExpr,
        inputs: ExpressionInputs<'_>,
        allowed: impl Fn(&str) -> bool,
    ) -> PolarsResult<Self> {
        let mut fields = BTreeSet::new();
        let mut entities = BTreeSet::new();
        let expression = lower_row(
            expression,
            |alias, field| {
                if !allowed(alias) {
                    return Err(MatchError::Invalid(format!(
                        "WHERE needs a single Node or Link binding for `{alias}`"
                    )));
                }
                fields.insert((alias.to_owned(), field.to_owned()));
                Ok(col(&format!("{alias}.{field}")))
            },
            &Default::default(),
            inputs,
            |alias, op| {
                if !allowed(alias) {
                    return Err(MatchError::Invalid(format!(
                        "invalid WHERE binding `{alias}`"
                    )));
                }
                if op == EntityField::Value {
                    return Err(MatchError::Invalid(
                        "project the entity through WITH before filtering its value".into(),
                    ));
                }
                entities.insert((alias.to_owned(), op));
                Ok(op.column(alias))
            },
        )
        .map_err(|err| PolarsError::ComputeError(err.to_string().into()))?;
        // A live cursor supplies the binding kinds only when the row arrives.
        let identity_pairs = (&expression)
            .into_iter()
            .filter_map(|expr| {
                let GDSExpr::AnonymousFunction { input, .. } = expr else {
                    return None;
                };
                if !crate::collections::dataframe::row_functions::CYPHER_EQUAL.matches(expr) {
                    return None;
                }
                let alias = |value: &GDSExpr| {
                    let GDSExpr::Column(name) = value else {
                        return None;
                    };
                    let (EntityField::Identity, alias) = EntityField::parse(name)? else {
                        return None;
                    };
                    Some(alias.to_owned())
                };
                Some((alias(&input[0])?, alias(&input[1])?))
            })
            .collect();
        Ok(Self {
            expression,
            fields,
            entities,
            identity_pairs,
        })
    }

    fn null_record_type(&self) -> crate::collections::dataframe::pl::DataType {
        use crate::collections::dataframe::pl::{DataType, Field, StructFunction};
        let names: BTreeSet<_> = (&self.expression)
            .into_iter()
            .filter_map(|expr| match expr {
                GDSExpr::Function {
                    function: FunctionExpr::StructExpr(StructFunction::FieldByName(name)),
                    ..
                } => Some(name.clone()),
                _ => None,
            })
            .collect();
        DataType::Struct(
            names
                .into_iter()
                .map(|name| Field::new(name, DataType::Null))
                .collect(),
        )
    }

    pub(crate) fn accepts(&self, row: &MatchRow) -> PolarsResult<bool> {
        for (left, right) in &self.identity_pairs {
            if matches!(
                (row.get(left), row.get(right)),
                (Some(MatchBinding::Node(_)), Some(MatchBinding::Link(_)))
                    | (Some(MatchBinding::Link(_)), Some(MatchBinding::Node(_)))
            ) {
                return Err(PolarsError::InvalidOperation(
                    "entity equality requires two Nodes or two Links".into(),
                ));
            }
        }
        let mut columns = Vec::with_capacity(self.fields.len());
        for (alias, field) in &self.fields {
            let value = match row.get(alias) {
                Some(MatchBinding::Node(node)) => node.property(field),
                Some(MatchBinding::Link(link)) => link.record.property(field),
                Some(MatchBinding::Null) => Ok(AnyValue::Null),
                _ => {
                    return Err(PolarsError::ComputeError(
                        format!("invalid WHERE binding `{alias}`").into(),
                    ))
                }
            };
            let value = match value {
                Err(PolarsError::ColumnNotFound(_)) => AnyValue::Null,
                other => other?,
            };
            columns.push(Column::new_scalar(
                format!("{alias}.{field}").into(),
                Scalar::new(value.dtype(), value.into_static()),
                1,
            ));
        }
        for (alias, op) in &self.entities {
            use crate::collections::dataframe::pl::{DataType, NamedFrom, Series};
            let value = match row.get(alias) {
                Some(MatchBinding::Node(node)) => {
                    op.check(BindingKind::Node)?;
                    if matches!(
                        op,
                        EntityField::Properties | EntityField::Keys | EntityField::Identity
                    ) {
                        columns.push(
                            op.read(&node.appearance(), BindingKind::Node, &op.key(alias))?
                                .into(),
                        );
                        continue;
                    }
                    if *op == EntityField::Labels {
                        AnyValue::List(Series::new("".into(), node.labels()?))
                    } else {
                        AnyValue::String(node.id()?)
                    }
                }
                Some(MatchBinding::Link(link)) => {
                    op.check(BindingKind::Link)?;
                    if *op == EntityField::Identity {
                        // properties() omits the stored kind needed for identity.
                        let row = link
                            .record
                            .object()
                            .dataframe()
                            .slice(link.record.row() as i64, 1);
                        columns.push(op.read(&row, BindingKind::Link, &op.key(alias))?.into());
                        continue;
                    }
                    if matches!(op, EntityField::Properties | EntityField::Keys) {
                        columns.push(
                            op.read(&link.record.properties(), BindingKind::Link, &op.key(alias))?
                                .into(),
                        );
                        continue;
                    }
                    if let Some(side) = op.endpoint() {
                        use super::gql_ir::Direction;
                        use crate::collections::dataframe::record;
                        let source = side == EndpointSide::Source;
                        let id = if source {
                            link.record.source()
                        } else {
                            link.record.target()
                        };
                        let graph = link.record.endpoint_namespace(Direction::Outgoing, source);
                        let mut endpoint = None;
                        for node in [link.start_node.as_ref(), link.end_node.as_ref()]
                            .into_iter()
                            .flatten()
                        {
                            if node.id()? == id && node.namespace() == graph {
                                endpoint = Some(node.appearance());
                                break;
                            }
                        }
                        if let Some(node) = endpoint {
                            let value =
                                record(node.column_names().iter().map(|name| col(name)).collect());
                            let key = op.key(alias);
                            columns
                                .push(node.select(&[value.alias(&key)])?.get_column(&key)?.into());
                            continue;
                        }
                        AnyValue::Null
                    } else if *op == EntityField::Type {
                        link.record.kind().map_or(AnyValue::Null, AnyValue::String)
                    } else {
                        AnyValue::String(link.record.id())
                    }
                }
                Some(MatchBinding::Null) => AnyValue::Null,
                _ => {
                    return Err(PolarsError::ComputeError(
                        format!("invalid WHERE entity `{alias}`").into(),
                    ))
                }
            };
            let dtype = match op {
                // A null input binding has no source schema. Polars still
                // resolves each field before applying the parent null mask.
                EntityField::Properties | EntityField::StartNode | EntityField::EndNode => {
                    self.null_record_type()
                }
                EntityField::Labels | EntityField::Keys => {
                    DataType::List(Box::new(DataType::String))
                }
                _ => DataType::String,
            };
            columns.push(Column::new_scalar(
                op.key(alias).into(),
                Scalar::new(dtype, value.into_static()),
                1,
            ));
        }
        let result = GDSDataFrame::new(DataFrame::new(1, columns)?)
            .lazy()
            .select_exprs(vec![self.expression.clone().alias("__where")])
            .collect()?;
        match result.column("__where")?.get(0)? {
            AnyValue::Boolean(value) => Ok(value),
            AnyValue::Null => Ok(false),
            _ => Err(PolarsError::ComputeError(
                "MATCH WHERE requires a Boolean expression".into(),
            )),
        }
    }

    pub(crate) fn terms(&self) -> BTreeMap<String, Vec<SourcePredicate>> {
        let mut terms = BTreeMap::<String, Vec<SourcePredicate>>::new();
        let mut pending = vec![&self.expression];
        while let Some(expr) = pending.pop() {
            if let GDSExpr::BinaryExpr {
                left,
                op: Operator::And | Operator::LogicalAnd,
                right,
            } = expr
            {
                pending.extend([right.as_ref(), left.as_ref()]);
            } else if let Some((alias, term)) = term(expr) {
                terms.entry(alias.to_owned()).or_default().push(term);
            }
        }
        terms
    }
}

fn field(expr: &GDSExpr) -> Option<(&str, &str)> {
    let GDSExpr::Column(name) = expr else {
        return None;
    };
    name.split_once('.')
}

fn membership_term<'a>(list: &GDSExpr, item: &'a GDSExpr) -> Option<(&'a str, SourcePredicate)> {
    let (alias, property) = field(item)?;
    Some((
        alias,
        SourcePredicate::In {
            property: property.into(),
            values: static_list(list)?,
        },
    ))
}

fn term(expr: &GDSExpr) -> Option<(&str, SourcePredicate)> {
    match expr {
        GDSExpr::BinaryExpr { left, op, right } => {
            let (alias, property, value, reverse) = if let Some((alias, property)) = field(left) {
                (alias, property, literal_value(right)?, false)
            } else {
                let (alias, property) = field(right)?;
                (alias, property, literal_value(left)?, true)
            };
            let op = match (op, reverse) {
                (Operator::Eq, _) => PredicateOperator::Eq,
                (Operator::Gt, false) | (Operator::Lt, true) => PredicateOperator::Gt,
                (Operator::GtEq, false) | (Operator::LtEq, true) => PredicateOperator::Gte,
                (Operator::Lt, false) | (Operator::Gt, true) => PredicateOperator::Lt,
                (Operator::LtEq, false) | (Operator::GtEq, true) => PredicateOperator::Lte,
                _ => return None,
            };
            if matches!(value, SourceValue::Bool(_)) && op != PredicateOperator::Eq {
                return None;
            }
            Some((
                alias,
                SourcePredicate::Compare {
                    op,
                    property: property.into(),
                    value,
                },
            ))
        }
        GDSExpr::Function {
            function: FunctionExpr::ListExpr(ListFunction::Contains { nulls_equal: true }),
            input,
        } => {
            let [list, item] = input.as_slice() else {
                return None;
            };
            membership_term(list, item)
        }
        GDSExpr::AnonymousFunction { input, .. } if row_functions::FLOW_IN.matches(expr) => {
            membership_term(&input[0], &input[1])
        }
        _ => None,
    }
}

fn static_list(expr: &GDSExpr) -> Option<Vec<SourceValue>> {
    // Evaluate a split before the provider scan only for literal text and
    // delimiter, whether the query uses Polars or a registered dialect.
    let literal_strings = |args: &[GDSExpr]| {
        args.iter()
            .all(|arg| matches!(literal_value(arg), Some(SourceValue::String(_))))
    };
    match expr {
        GDSExpr::Literal(LiteralValue::Scalar(_)) => {}
        GDSExpr::Function {
            function: FunctionExpr::StringExpr(StringFunction::Split(false)),
            input,
        } if literal_strings(input) => {}
        GDSExpr::AnonymousFunction { input, .. }
            if (row_functions::FLOW_SPLIT.matches(expr)
                || row_functions::CYPHER_SPLIT.matches(expr))
                && literal_strings(input) => {}
        _ => return None,
    }
    let frame = GDSDataFrame::new(DataFrame::new(1, vec![]).ok()?)
        .lazy()
        .select_exprs(vec![expr.clone().alias("__items")])
        .collect()
        .ok()?;
    let AnyValue::List(items) = frame.column("__items").ok()?.get(0).ok()? else {
        return None;
    };
    let mut values = Vec::new();
    for item in items.iter() {
        let value = finite_value(item)?;
        if !values.contains(&value) {
            values.push(value);
        }
    }
    Some(values)
}

pub(super) enum AnchorResolution {
    Unknown,
    Empty,
    Candidates(LinkAnchors),
}

pub(super) struct LinkAnchors {
    pub side: EndpointSide,
    pub ids: Vec<String>,
    pub starts_every_hop: bool,
    filters: Vec<(NodePattern, Vec<SourcePredicate>)>,
}

impl LinkAnchors {
    // Each hop must constrain this stored side. The shared table needs
    // the union of those IDs, even if adjacent hops change direction.
    fn for_side(
        side: EndpointSide,
        first: &NodePattern,
        links: &[LinkPattern],
        nodes: &[Vec<SourcePredicate>],
    ) -> Option<Self> {
        let mut ids = BTreeSet::new();
        let mut starts_every_hop = true;
        let mut filters = Vec::new();
        let mut previous = None;
        for (i, link) in links.iter().enumerate() {
            // Either stored endpoint may satisfy an arrowless hop. A filter
            // for only one side would discard valid reverse walks.
            let start = EndpointSide::anchor(link.direction?) == side;
            starts_every_hop &= start;
            let index = if start { i } else { i + 1 };
            // Adjacent hops can share the same middle Node.
            if previous == Some(index) {
                continue;
            }
            previous = Some(index);
            let role = &nodes[index];
            if let Some(id) = role.iter().find_map(SourcePredicate::pinned_id) {
                ids.insert(id.clone());
                continue;
            }
            if let Some(values) = role.iter().find_map(|term| match term {
                SourcePredicate::In { property, values } if property == "id" => Some(values),
                _ => None,
            }) {
                for value in values {
                    let SourceValue::String(id) = value else {
                        return None;
                    };
                    ids.insert(id.clone());
                }
                continue;
            }
            let pattern = if index == 0 {
                first
            } else {
                &links[index - 1].target
            };
            if role.is_empty() && pattern.label.is_none() && pattern.properties.is_empty() {
                return None;
            }
            filters.push((pattern.clone(), role.clone()));
        }
        Some(Self {
            side,
            ids: ids.into_iter().collect(),
            starts_every_hop,
            filters,
        })
    }

    /// Resolve per-role filters only against the already materialized Node
    /// snapshot. An empty required role rules out the whole MATCH, even
    /// when another hop on the same side has candidates.
    pub fn resolve(
        mut self,
        source: Option<&NodeSource>,
        batch: usize,
    ) -> SourceResult<AnchorResolution> {
        if !self.filters.is_empty() {
            let Some(source) = source else {
                return Ok(AnchorResolution::Unknown);
            };
            let mut ids = BTreeSet::from_iter(self.ids);
            for (pattern, terms) in self.filters.drain(..) {
                let mut plan = source.clone().matching(&pattern)?.scan();
                for term in terms {
                    let predicate = term.expression(&mut plan)?;
                    plan = plan.filter(predicate);
                }
                let candidates = plan
                    .select_exprs(vec![col("id")])
                    .limit(IdxSize::try_from(batch.saturating_add(1)).unwrap_or(IdxSize::MAX))
                    .collect()?;
                if candidates.height() == 0 {
                    return Ok(AnchorResolution::Empty);
                }
                if candidates.height() > batch {
                    return Ok(AnchorResolution::Unknown);
                }
                ids.extend(
                    candidates
                        .column("id")?
                        .str()?
                        .iter()
                        .flatten()
                        .map(str::to_owned),
                );
                if ids.len() > batch {
                    return Ok(AnchorResolution::Unknown);
                }
            }
            self.ids = ids.into_iter().collect();
        }
        Ok(if self.ids.is_empty() {
            AnchorResolution::Empty
        } else {
            AnchorResolution::Candidates(self)
        })
    }
}

/// A Statement materializes one table per provider. A restriction is safe
/// only if it admits every occurrence required by every alias of that table.
#[derive(Default)]
pub(super) struct ScanPlan {
    pub nodes: bool,
    pub links: bool,
    pub node_terms: Vec<SourcePredicate>,
    pub link_anchors: Vec<LinkAnchors>,
    pub requires_node_match: bool,
    pub link_terms: Vec<SourcePredicate>,
}

impl ScanPlan {
    pub fn for_statement(tree: &AstNode, inputs: ExpressionInputs<'_>) -> Self {
        let mut plan = Self::default();
        let mut optional_link = false;
        let mut direct = None;
        let mut pattern = None;
        let mut matches = 0;
        let mut pending = vec![tree];
        while let Some(ast) = pending.pop() {
            match ast {
                AstNode::MatchRange { .. }
                | AstNode::MatchRanges { .. }
                | AstNode::OptionalPath { .. } => {
                    // The anchors of later segments and intermediate Nodes
                    // may be outside the endpoint predicates.
                    matches += 1;
                    plan.nodes = true;
                    plan.links |= ast.path_segments().iter().any(|s| s.width() > 0);
                }
                AstNode::Match { start, links } | AstNode::MatchNext { start, links, .. } => {
                    matches += 1;
                    pattern = Some((start, links));
                    plan.nodes = true;
                    plan.links |= !links.is_empty();
                }
                AstNode::OptionalLink { .. } => {
                    plan.links = true;
                    optional_link = true;
                }
                AstNode::Where { input, .. } | AstNode::ArgumentEquals { input, .. } => {
                    if matches!(input.as_ref(), AstNode::Match { .. }) {
                        direct = Some(ast);
                    }
                }
                _ => {}
            }
            pending.extend(ast.children());
        }
        // Nested MATCH operations can consume unrelated rows from either table.
        let Some((start, links)) = pattern.filter(|_| matches == 1) else {
            return plan;
        };
        // The actual lowering still owns validation, scope and the complete WHERE.
        let mut terms = match direct {
            Some(AstNode::Where { predicate, .. }) => {
                let Ok(predicate) = RowPredicate::with_inputs(predicate, inputs, |_| true) else {
                    return plan;
                };
                predicate.terms()
            }
            Some(AstNode::ArgumentEquals {
                property, argument, ..
            }) => {
                let Some(value) = inputs.args.and_then(|args| args.get(argument)) else {
                    return plan;
                };
                if matches!(value, SourceValue::Number(n) if !n.is_finite()) {
                    return plan;
                }
                BTreeMap::from([(
                    property.variable.clone(),
                    vec![SourcePredicate::Compare {
                        op: PredicateOperator::Eq,
                        property: property.name.clone(),
                        value: value.clone(),
                    }],
                )])
            }
            _ => BTreeMap::new(),
        };
        let mut nodes = Vec::new();
        for node in std::iter::once(start).chain(links.iter().map(|link| &link.target)) {
            // A computed pattern property can observe the whole source column.
            if node
                .properties
                .values()
                .chain(node.identity.iter())
                .any(|value| !matches!(value, GDSExpr::Literal(_)))
            {
                return plan;
            }
            // A repeated alias binds its first occurrence. Later occurrences
            // constrain identity only and may have different property values.
            let mut role = terms.remove(&node.variable).unwrap_or_default();
            if let Some(value @ SourceValue::String(_)) = node
                .identity
                .as_ref()
                .or_else(|| node.properties.get("id"))
                .and_then(literal_value)
            {
                role.push(SourcePredicate::Compare {
                    op: PredicateOperator::Eq,
                    property: "id".into(),
                    value,
                });
            }
            nodes.push(role);
        }
        if !optional_link {
            plan.requires_node_match = !links.is_empty();
            if let Some(first) = links.first().and_then(|link| link.direction) {
                plan.link_anchors = [first, first.reversed()]
                    .into_iter()
                    .filter_map(|direction| {
                        LinkAnchors::for_side(EndpointSide::anchor(direction), start, links, &nodes)
                    })
                    .collect();
            }
            let roles = links
                .iter()
                .map(|link| {
                    link.variable
                        .as_ref()
                        .and_then(|alias| terms.remove(alias))
                        .unwrap_or_default()
                })
                .collect();
            plan.link_terms = shared_terms(roles);
        }
        plan.node_terms = shared_terms(nodes);
        plan
    }
}

fn shared_terms(mut roles: Vec<Vec<SourcePredicate>>) -> Vec<SourcePredicate> {
    if roles.iter().any(Vec::is_empty) {
        return vec![];
    }
    let Some(first) = roles.pop() else {
        return vec![];
    };
    if roles.is_empty() {
        return first;
    }
    let mut shared = Vec::new();
    for term in first {
        if roles.iter().all(|role| role.contains(&term)) {
            shared.push(term);
        } else if let SourcePredicate::Compare {
            op: PredicateOperator::Eq,
            property,
            value,
        } = term
        {
            // Different required values for one column form a safe union.
            // The join and original WHERE still assign values to their roles.
            let mut values = vec![value];
            for role in &roles {
                let Some(other) = role.iter().find_map(|term| match term {
                    SourcePredicate::Compare {
                        op: PredicateOperator::Eq,
                        property: name,
                        value,
                    } if name == &property => Some(value),
                    _ => None,
                }) else {
                    values.clear();
                    break;
                };
                if !values.contains(other) {
                    values.push(other.clone());
                }
            }
            if !values.is_empty() {
                shared.push(SourcePredicate::In { property, values });
            }
        }
    }
    shared
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::{
        lit,
        pl::{NamedFrom, Series, NULL},
    };
    use crate::collections::dataset::dsl::functions::graph::{
        cypher, gql_col, gql_in, gql_in_strict, gql_split,
    };

    #[test]
    fn entity_functions_live_where_can_inspect_a_null_input_binding() {
        use crate::collections::dataset::dsl::functions::graph::{gql_field, gql_properties};
        let row = MatchRow::from([("r".into(), MatchBinding::Null)]);
        let props = gql_properties("r");
        let weight = gql_field(props.clone(), "weight");
        let predicate = props.is_null().and(weight.clone().is_null());
        let accepts = |expr| {
            RowPredicate::prepare(&expr, None, |name| name == "r")
                .unwrap()
                .accepts(&row)
                .unwrap()
        };
        assert!(accepts(predicate));
        assert!(accepts(
            crate::collections::dataset::dsl::functions::graph::gql_keys("r").is_null()
        ));
        assert!(!accepts(weight.gt_eq(lit(7_i64))));
    }

    #[test]
    fn membership_hints_deduplicate_static_values_and_leave_null_lists_local() {
        let token = gql_col("t", "pos");
        let hints = |items| {
            RowPredicate::prepare(&gql_in(token.clone(), items), None, |alias| alias == "t")
                .unwrap()
                .terms()
        };
        let terms = hints(gql_split(lit("NOUN,VERB,NOUN"), lit(",")));
        assert_eq!(
            terms["t"],
            [SourcePredicate::In {
                property: "pos".into(),
                values: vec![
                    SourceValue::String("NOUN".into()),
                    SourceValue::String("VERB".into())
                ]
            }]
        );
        let items = gql_split(lit("NOUN,VERB"), lit(","));
        let strict = gql_in_strict(token.clone(), items.clone());
        let prepare = |expr| {
            RowPredicate::prepare(&expr, None, |alias| alias == "t")
                .unwrap()
                .terms()
        };
        assert_eq!(prepare(strict.clone()), terms);
        assert_eq!(prepare(items.list().contains(token.clone(), true)), terms);
        assert!(prepare(strict.not()).is_empty());
        assert_eq!(hints(cypher::split(lit("NOUN,VERB,NOUN"), lit(","))), terms);
        assert_eq!(hints(lit("NOUN,VERB,NOUN").str().split(lit(","))), terms);
        assert!(hints(gql_split(lit("NOUN,VERB"), gql_col("t", "sep"))).is_empty());
        assert!(hints(gql_split(lit("NOUN,VERB"), lit(NULL))).is_empty());
        let values = AnyValue::List(Series::new("".into(), [Some("NOUN"), None]));
        let list = GDSExpr::Literal(LiteralValue::Scalar(Scalar::new(values.dtype(), values)));
        assert!(hints(list).is_empty());
    }
}
