//! Named MATCH paths in the Kernel. A Polars record holds two ordered
//! lists so Nodes and Links can have different schemas. The ith Link
//! connects Node i to Node i + 1 in traversal order.
use super::{
    super::{gql_ir::EntityField, source_provider::EndpointSide},
    col, lit, renamed, BindingKind, BoundFrame, GDSExpr, GraphSources, MatchError,
};
use crate::collections::dataframe::{
    pl::{DataType, PolarsResult, SchemaRef, NULL},
    record, struct_ns, when,
};

fn relationship(
    schema: &SchemaRef,
    prefix: &str,
    start: GDSExpr,
    end: GDSExpr,
) -> PolarsResult<GDSExpr> {
    let mut fields: Vec<_> = schema
        .iter_names()
        .filter_map(|column| {
            let name = column.strip_prefix(prefix)?;
            (!matches!(name, "type" | "startNode" | "endNode" | "properties"))
                .then(|| col(column).alias(name))
        })
        .collect();
    fields.extend([
        EntityField::Type
            .expression(schema, prefix, BindingKind::Link)?
            .alias("type"),
        start.alias("startNode"),
        end.alias("endNode"),
        EntityField::Properties
            .expression(schema, prefix, BindingKind::Link)?
            .alias("properties"),
    ]);
    Ok(record(fields))
}

fn node_record(schema: &SchemaRef, slot: &str) -> GDSExpr {
    let prefix = format!("{slot}_");
    record(
        schema
            .iter_names()
            .filter_map(|column| {
                column
                    .strip_prefix(&prefix)
                    .map(|name| col(column).alias(name))
            })
            .collect(),
    )
}

/// Fixed patterns already joined both Nodes. Keep their slots until an
/// endpoint is requested, including anonymous Nodes and OPTIONAL misses.
#[derive(Clone)]
pub(super) enum LinkEnds {
    Joined {
        from: String,
        to: String,
        direction: Option<super::Direction>,
    },
    Projected,
}

impl LinkEnds {
    fn projected_key(link: &str, side: EndpointSide) -> String {
        format!("__fq_endpoint_{link}_{}", side.column())
    }

    pub(super) fn read(&self, schema: &SchemaRef, link: &str, side: EndpointSide) -> GDSExpr {
        let Self::Joined {
            from,
            to,
            direction,
        } = self
        else {
            return col(&Self::projected_key(link, side));
        };
        // Reversing the traversal permutation recovers stored order.
        let [source, target] = super::orient(
            link,
            *direction,
            node_record(schema, from),
            node_record(schema, to),
        );
        let value = if side == EndpointSide::Source {
            source
        } else {
            target
        };
        when(col(&super::field(link, "id")).is_not_null())
            .then(value)
            .otherwise(lit(NULL))
    }

    // A correlated branch may import a Link without either adjacent alias.
    pub(super) fn project(
        &self,
        schema: &SchemaRef,
        link: &str,
        slot: &str,
        projection: &mut Vec<GDSExpr>,
    ) -> Self {
        for side in [EndpointSide::Source, EndpointSide::Target] {
            projection.push(
                self.read(schema, link, side)
                    .alias(Self::projected_key(slot, side)),
            );
        }
        Self::Projected
    }
}

// A record's shape cannot establish graph identity. Track only values
// produced by a named MATCH and operations that keep its records intact.
#[derive(Clone, PartialEq, Eq)]
pub(super) enum PathValue {
    Path,
    Element(BindingKind),
    // COLLECT adds one layer. Each UNWIND or indexed selection removes one.
    List(Box<Self>),
}

fn entity_schema(dtype: &DataType) -> Result<SchemaRef, MatchError> {
    let DataType::Struct(fields) = dtype else {
        return Err(MatchError::Invalid("expected an entity record".into()));
    };
    Ok(std::sync::Arc::new(fields.iter().cloned().collect()))
}

// Aliases and list elements share one projection. Only identity and Node
// metadata need a schema probe. ID and Link fields have fixed names.
fn entity_projection(
    op: EntityField,
    kind: BindingKind,
    value: GDSExpr,
    schema: impl FnOnce() -> Result<SchemaRef, MatchError>,
) -> Result<GDSExpr, MatchError> {
    use crate::collections::dataframe::row_functions;
    op.check(kind)?;
    let field = |name: &str| struct_ns(value.clone()).field_exact(name);
    if op == EntityField::Value {
        return Ok(value);
    }
    if op == EntityField::Id {
        return Ok(field("id"));
    }
    if let Some(side) = op.endpoint() {
        return selected_endpoint(value, &schema()?, side);
    }
    // Link records already carry the effective type and user-only fields.
    // Traversal endpoints must never leak into keys().
    if kind == BindingKind::Link && op != EntityField::Identity {
        return Ok(match op {
            EntityField::Keys => row_functions::PROPERTY_KEYS.call(vec![field("properties")]),
            EntityField::Type | EntityField::Properties => field(op.name()),
            _ => unreachable!("checked Link operation"),
        });
    }
    // Reuse the flat projection for label precedence, sparse properties
    // and identity, substituting record fields for source columns.
    Ok(op
        .expression(&schema()?, "", kind)?
        .map_expr(|part| match part {
            GDSExpr::Column(name) => field(&name),
            other => other,
        }))
}

// The Path envelope keeps traversal order. Match the stored source
// using the same (namespace, id) key as MATCH, even when IDs coincide.
fn selected_endpoint(
    value: GDSExpr,
    edge: &SchemaRef,
    side: EndpointSide,
) -> Result<GDSExpr, MatchError> {
    let DataType::Struct(fields) = edge.try_get("startNode")? else {
        return Err(MatchError::Invalid(
            "expected a Node at the start of the Link".into(),
        ));
    };
    let node: SchemaRef = std::sync::Arc::new(fields.iter().cloned().collect());
    let namespace = |schema, value: GDSExpr, endpoint| {
        super::super::source_access::namespace_expr(schema, "", endpoint)
            .unwrap_or_else(|| lit("virtual"))
            .map_expr(|expr| match expr {
                GDSExpr::Column(name) => struct_ns(value.clone()).field_exact(&name),
                other => other,
            })
    };
    let field = |name: &str| struct_ns(value.clone()).field_exact(name);
    let start = field("startNode");
    let end = field("endNode");
    let forward = field("source")
        .eq(struct_ns(start.clone()).field_exact("id"))
        .and(namespace(edge, value, Some("_leftGraph")).eq(namespace(&node, start.clone(), None)));
    let (yes, no) = if side == EndpointSide::Source {
        (start, end)
    } else {
        (end, start)
    };
    Ok(when(forward).then(yes).otherwise(no))
}

fn ordered_keys(
    item: &PathValue,
    values: GDSExpr,
    dtype: &DataType,
) -> Result<GDSExpr, MatchError> {
    let DataType::List(inner) = dtype else {
        return Err(MatchError::Invalid(
            "expected a list of graph values".into(),
        ));
    };
    Ok(values
        .list()
        .eval(item.identity_key(GDSExpr::Element, inner)?))
}

fn path_keys(value: &GDSExpr, dtype: &DataType) -> Result<GDSExpr, MatchError> {
    let DataType::Struct(fields) = dtype else {
        return Err(MatchError::Invalid("expected a Path record".into()));
    };
    let schema: SchemaRef = std::sync::Arc::new(fields.iter().cloned().collect());
    let keys = |name: &str, kind| {
        let values = struct_ns(value.clone()).field_exact(name);
        Ok::<_, MatchError>(
            ordered_keys(&PathValue::Element(kind), values, schema.try_get(name)?)?.alias(name),
        )
    };
    let visits = record(vec![
        keys("nodes", BindingKind::Node)?,
        keys("relationships", BindingKind::Link)?,
    ]);
    // A struct containing null fields would still be a present value.
    Ok(when(value.clone().is_not_null())
        .then(visits)
        .otherwise(lit(NULL)))
}

// A homogeneous list can represent a whole Path only in the zero-hop
// case [node]. Supply the other list as empty, preserving a null input.
fn list_as_path(item: &PathValue, values: GDSExpr) -> GDSExpr {
    let empty = values.clone().list().slice(lit(0i64), lit(0u32));
    let (nodes, links) = if matches!(item, PathValue::Element(BindingKind::Node)) {
        (values.clone(), empty)
    } else {
        (empty, values.clone())
    };
    when(values.is_not_null())
        .then(record(vec![
            nodes.alias("nodes"),
            links.alias("relationships"),
        ]))
        .otherwise(lit(NULL))
}

impl PathValue {
    pub(super) fn identity_key(
        &self,
        value: GDSExpr,
        dtype: &DataType,
    ) -> Result<GDSExpr, MatchError> {
        match self {
            Self::Element(kind) => {
                entity_projection(EntityField::Identity, *kind, value, || entity_schema(dtype))
            }
            Self::List(item) => ordered_keys(item, value, dtype),
            Self::Path => path_keys(&value, dtype),
        }
    }

    pub(super) fn collect_distinct(
        &self,
        value: GDSExpr,
        dtype: &DataType,
    ) -> Result<GDSExpr, MatchError> {
        let key = self.identity_key(value.clone(), dtype)?;
        let present = key.clone().is_not_null();
        // Polars supports nested fields in a struct key, but its direct
        // list mask requires a scalar inner type. Keep nulls outside the
        // wrapper so a missing list never becomes a collected value.
        let key = match self {
            Self::List(item) if !matches!(item.as_ref(), Self::Element(_)) => {
                record(vec![key.alias("items")])
            }
            _ => key,
        };
        Ok(value
            .filter(present.and(key.is_first_distinct()))
            .implode(true))
    }

    pub(super) fn list(self) -> Self {
        Self::List(Box::new(self))
    }

    pub(super) fn element(self) -> Option<Self> {
        match self {
            Self::List(item) => Some(*item),
            _ => None,
        }
    }
}

pub(super) fn needs_resolution(expr: &GDSExpr) -> bool {
    use crate::collections::dataframe::pl::{DataTypeExpr, DataTypeFunction};
    expr.into_iter().any(|part| match part {
        GDSExpr::DataTypeFunction(DataTypeFunction::Eq(DataTypeExpr::OfExpr(input), _)) => {
            needs_resolution(input)
        }
        GDSExpr::AnonymousFunction { .. } => {
            EntityField::parse_call(part).is_some()
                || crate::collections::dataframe::row_functions::CYPHER_EQUAL.matches(part)
                || crate::collections::dataframe::row_functions::FLOW_EQUAL.matches(part)
        }
        _ => false,
    })
}

// A nested list source belongs to the enclosing scope. The element and
// captured variables in its body are relative to the new binder.
fn list_depth(expr: &GDSExpr) -> Option<usize> {
    match expr {
        GDSExpr::Element => Some(0),
        GDSExpr::Column(name) => super::super::gql_ir::list_scope::distance(name),
        _ => None,
    }
}

// A schema probe must be valid outside the comprehension. Substitute only
// references to enclosing binders, leaving any inner list bodies intact.
// The executable key still reads the actual element at each position.
fn schema_probe(expr: &GDSExpr, scopes: &[GDSExpr]) -> GDSExpr {
    if scopes.is_empty() {
        return expr.clone();
    }
    super::super::gql_ir::list_scope::rewrite(expr.clone(), 0, &mut |node, depth| {
        list_depth(&node)
            .and_then(|level| level.checked_sub(depth))
            .and_then(|level| scopes.iter().rev().nth(level))
            .cloned()
            .unwrap_or(node)
    })
}

impl BoundFrame {
    // Every possible result must have the same origin. Only a literal
    // null (including an omitted ELSE) is neutral. An unknown record is
    // never evidence of a Node or Link, even in an unreachable arm.
    fn choice_origin<'a>(
        &self,
        values: impl IntoIterator<Item = &'a GDSExpr>,
        scopes: &mut Vec<Option<PathValue>>,
    ) -> Option<PathValue> {
        let mut origin = None;
        for value in values {
            if value == &lit(crate::collections::dataframe::pl::NULL) {
                continue;
            }
            let candidate = self.scoped_origin(value, scopes)?;
            if origin.is_some_and(|expected| expected != candidate) {
                return None;
            }
            origin = Some(candidate);
        }
        origin
    }

    pub(super) fn path_origin(&self, expr: &GDSExpr) -> Option<PathValue> {
        self.scoped_origin(expr, &mut Vec::new())
    }

    fn scoped_origin(
        &self,
        expr: &GDSExpr,
        scopes: &mut Vec<Option<PathValue>>,
    ) -> Option<PathValue> {
        use crate::collections::dataframe::pl::{
            EvalVariant, FunctionExpr, ListFunction, StructFunction,
        };
        if let Some(depth) = list_depth(expr) {
            return scopes.iter().rev().nth(depth)?.clone();
        }
        if let Some((op, _, _)) = EntityField::parse_call(expr) {
            // The operand is checked when the call is lowered.
            return op.endpoint().map(|_| PathValue::Element(BindingKind::Node));
        }
        match expr {
            GDSExpr::Alias(value, _) => self.scoped_origin(value, scopes),
            GDSExpr::Column(name) => {
                if let Some((op, alias)) = EntityField::parse(name) {
                    if op == EntityField::Value {
                        let kind = self
                            .path_element(alias)
                            .map(|(_, kind)| kind)
                            .or_else(|| self.visible_binding(alias).map(|(_, kind)| *kind))?;
                        return (kind != BindingKind::Record).then_some(PathValue::Element(kind));
                    }
                    // Expression resolution validates the Link before installation.
                    return op.endpoint().map(|_| PathValue::Element(BindingKind::Node));
                }
                self.path_values.get(name.strip_prefix("$with.")?).cloned()
            }
            // The list input check preserves a known list origin, but it
            // cannot turn an arbitrary record into a graph element.
            GDSExpr::AnonymousFunction { input, .. }
                if crate::collections::dataframe::row_functions::LIST_INPUT.matches(expr)
                    || crate::collections::dataframe::row_functions::COMPREHENSION_INPUT
                        .matches(expr) =>
            {
                self.scoped_origin(input.first()?, scopes)
                    .filter(|origin| matches!(origin, PathValue::List(_)))
            }
            // Polars lowers first, last and dynamic lookups to Get. Only
            // the list supplies the entity kind, never the index expression.
            GDSExpr::Function {
                function: FunctionExpr::ListExpr(ListFunction::Get(true)),
                input,
            } => self.scoped_origin(input.first()?, scopes)?.element(),
            GDSExpr::Function {
                function: FunctionExpr::ListExpr(ListFunction::Slice),
                input,
            } => self.scoped_origin(input.first()?, scopes),
            GDSExpr::Ternary { truthy, falsy, .. } => {
                self.choice_origin([truthy.as_ref(), falsy.as_ref()], scopes)
            }
            GDSExpr::Function {
                function: FunctionExpr::Coalesce,
                input,
            } => self.choice_origin(input, scopes),
            // Filters and reversal keep the input list. A projection gets
            // its own origin from the body, never from the output fields.
            GDSExpr::Eval {
                expr,
                evaluation,
                variant: EvalVariant::List,
            } => match evaluation.as_ref() {
                GDSExpr::Filter { input, .. } if matches!(input.as_ref(), GDSExpr::Element) => {
                    self.scoped_origin(expr, scopes)
                }
                GDSExpr::Function {
                    function: FunctionExpr::Reverse,
                    input,
                } if matches!(input.as_slice(), [GDSExpr::Element]) => {
                    self.scoped_origin(expr, scopes)
                }
                _ => {
                    let item = self
                        .scoped_origin(expr, scopes)
                        .and_then(PathValue::element);
                    scopes.push(item);
                    let output = self.scoped_origin(evaluation, scopes);
                    scopes.pop();
                    output.map(PathValue::list)
                }
            },
            GDSExpr::Function {
                function: FunctionExpr::StructExpr(StructFunction::FieldByName(name)),
                input,
            } => match (self.scoped_origin(input.first()?, scopes)?, name.as_str()) {
                (PathValue::Path, "nodes") => Some(PathValue::Element(BindingKind::Node).list()),
                (PathValue::Path, "relationships") => {
                    Some(PathValue::Element(BindingKind::Link).list())
                }
                // Stored endpoint selection lowers to a choice between these
                // two traversal Nodes. Only a known Link supplies them.
                (PathValue::Element(BindingKind::Link), "startNode" | "endNode") => {
                    Some(PathValue::Element(BindingKind::Node))
                }
                _ => None,
            },
            _ => None,
        }
    }

    pub(super) fn path_element(&self, alias: &str) -> Option<(&str, BindingKind)> {
        match self.path_values.get(alias)? {
            PathValue::Element(kind) => Some((self.variables.get(alias)?, *kind)),
            _ => None,
        }
    }

    // For a list binder, retain a schema probe for one element of the
    // original list. Evaluation still uses the current element, including
    // outer references in nested comprehensions.
    pub(super) fn entity_expressions(
        &self,
        expr: GDSExpr,
        args: super::ExpressionInputs<'_>,
        scopes: &mut Vec<GDSExpr>,
    ) -> Result<GDSExpr, MatchError> {
        use crate::collections::dataframe::{
            pl::{DataTypeExpr, DataTypeFunction, EvalVariant, PolarsError, TreeWalker},
            row_functions::{CYPHER_EQUAL, FLOW_EQUAL},
        };
        use std::sync::Arc;
        let expr = match expr {
            GDSExpr::Eval {
                expr,
                evaluation,
                variant: EvalVariant::List,
            } => {
                let items = self.entity_expressions(Arc::unwrap_or_clone(expr), args, scopes)?;
                scopes.push(schema_probe(&items, scopes).list().first());
                let body =
                    self.entity_expressions(Arc::unwrap_or_clone(evaluation), args, scopes)?;
                scopes.pop();
                return Ok(GDSExpr::Eval {
                    expr: Arc::new(items),
                    evaluation: Arc::new(body),
                    variant: EvalVariant::List,
                });
            }
            GDSExpr::DataTypeFunction(DataTypeFunction::Eq(DataTypeExpr::OfExpr(input), dtype)) => {
                let value = self.entity_expressions(*input, args, scopes)?;
                return Ok(DataTypeExpr::OfExpr(Box::new(value)).equals(dtype));
            }
            other => other.map_children(
                &mut |child, _| {
                    self.entity_expressions(child, args, scopes)
                        .map_err(|error| PolarsError::InvalidOperation(error.to_string().into()))
                },
                &mut (),
            )?,
        };
        if let Some((op, value, property)) = EntityField::parse_call(&expr) {
            let probe = schema_probe(value, scopes);
            let Some(PathValue::Element(kind)) = self.path_origin(&probe) else {
                return Err(MatchError::Invalid(format!(
                    "{}() requires a Node or Link expression",
                    op.name()
                )));
            };
            let projected = entity_projection(op, kind, value.clone(), || {
                entity_schema(&self.probe_dtype(&probe, args)?)
            })?;
            let Some(name) = property else {
                return Ok(projected);
            };
            // Probe the public record so reserved fields and Link traversal
            // metadata never become user properties.
            let properties = schema_probe(&projected, scopes);
            if entity_schema(&self.probe_dtype(&properties, args)?)?.contains(name) {
                return Ok(struct_ns(projected).field_exact(name));
            }
            // Retain the binder even on an empty list or a constant null read.
            return Ok(when(value.clone().is_null())
                .then(lit(NULL))
                .otherwise(lit(NULL)));
        }
        let equality = if CYPHER_EQUAL.matches(&expr) {
            &CYPHER_EQUAL
        } else if FLOW_EQUAL.matches(&expr) {
            &FLOW_EQUAL
        } else {
            return Ok(expr);
        };
        let GDSExpr::AnonymousFunction { input, .. } = &expr else {
            unreachable!()
        };
        let (left, right) = (&input[0], &input[1]);
        let a = self.comparison_key(left, args, scopes)?;
        let b = self.comparison_key(right, args, scopes)?;
        match (a, b) {
            (None, None) => Ok(expr),
            (Some((PathValue::Element(x), a)), Some((PathValue::Element(y), b))) if x == y => {
                Ok(equality.call(vec![a, b]))
            }
            (Some((PathValue::Path, a)), Some((PathValue::Path, b)))
            | (Some((PathValue::List(_), a)), Some((PathValue::List(_), b))) => {
                Ok(equality.call(vec![a, b]))
            }
            (Some((PathValue::Path, path)), Some((PathValue::List(item), list)))
            | (Some((PathValue::List(item), list)), Some((PathValue::Path, path))) => {
                Ok(equality.call(vec![path, list_as_path(&item, list)]))
            }
            (Some((_, key)), None) if right == &lit(NULL) => {
                Ok(equality.call(vec![key, lit(NULL)]))
            }
            (None, Some((_, key))) if left == &lit(NULL) => Ok(equality.call(vec![lit(NULL), key])),
            _ => Err(MatchError::Invalid(
                "incompatible graph values in equality comparison".into(),
            )),
        }
    }

    fn comparison_key(
        &self,
        expr: &GDSExpr,
        args: super::ExpressionInputs<'_>,
        scopes: &[GDSExpr],
    ) -> Result<Option<(PathValue, GDSExpr)>, MatchError> {
        match expr {
            GDSExpr::Alias(inner, _) => return self.comparison_key(inner, args, scopes),
            GDSExpr::Column(name) => {
                if let Some((EntityField::Identity, alias)) = EntityField::parse(name) {
                    let kind = match self.path_element(alias) {
                        Some((_, kind)) => kind,
                        None => self.binding(alias)?.1,
                    };
                    EntityField::Identity.check(kind)?;
                    return Ok(Some((PathValue::Element(kind), expr.clone())));
                }
                if let Some(alias) = name.strip_prefix("$with.") {
                    if let Some((_, kind)) = self.path_element(alias) {
                        return Ok(Some((
                            PathValue::Element(kind),
                            EntityField::Identity.column(alias),
                        )));
                    }
                }
            }
            _ => {}
        }
        let probe = schema_probe(expr, scopes);
        let Some(origin) = self.path_origin(&probe) else {
            return Ok(None);
        };
        // Resolve the schema only after graph origin has been established.
        // A user record with an id field never reaches this projection.
        let key = origin.identity_key(expr.clone(), &self.probe_dtype(&probe, args)?)?;
        Ok(Some((origin, key)))
    }

    fn probe_dtype(
        &self,
        probe: &GDSExpr,
        args: super::ExpressionInputs<'_>,
    ) -> Result<DataType, MatchError> {
        let sample = self.expression(probe, args)?;
        let schema = self
            .frame
            .clone()
            .select_exprs(vec![sample.alias("entity")])
            .collect_schema()?;
        Ok(schema.try_get("entity")?.clone())
    }

    // A projected Link keeps the same shape as relationships(path).
    pub(super) fn link_value(&self, schema: &SchemaRef, link: &str) -> Result<GDSExpr, MatchError> {
        let ends = self
            .link_ends
            .get(link)
            .ok_or_else(|| MatchError::Invalid("missing Link endpoints".into()))?;
        let edge = relationship(
            schema,
            &format!("{link}_"),
            ends.read(schema, link, EndpointSide::Source),
            ends.read(schema, link, EndpointSide::Target),
        )?;
        Ok(when(col(&super::field(link, "id")).is_not_null())
            .then(edge)
            .otherwise(lit(NULL)))
    }

    pub(super) fn element_expression(
        &self,
        slot: &str,
        kind: BindingKind,
        op: EntityField,
    ) -> Result<GDSExpr, MatchError> {
        entity_projection(op, kind, col(slot), || {
            entity_schema(self.frame.clone().collect_schema()?.try_get(slot)?)
        })
    }

    /// Join successful whole Paths back to the exact input occurrence.
    /// Parallel Links can produce identical anchor IDs but different WHERE
    /// outcomes. Grouping by anchor identity would mix those rows.
    pub(super) fn optional_path(
        mut self,
        mut path: Self,
        predicate: Option<&GDSExpr>,
        args: super::ExpressionInputs<'_>,
        shortest: Option<bool>,
    ) -> Result<Self, MatchError> {
        use crate::collections::dataframe::{
            pl::{JoinArgs, MaintainOrderJoin},
            JoinType,
        };
        const ROW: &str = "__fq_optional_row";
        for name in path.variables.keys() {
            if self.bindings.contains_key(name) || self.variables.contains_key(name) {
                return Err(MatchError::Invalid(format!(
                    "optional Path or Link list variable `{name}` must be fresh"
                )));
            }
        }
        let columns = path.frame.columns()?;
        self.frame = self.frame.with_row_index(ROW, None).cache();
        let original = self.frame.clone();
        self.variables.extend(std::mem::take(&mut path.variables));
        self.path_values
            .extend(std::mem::take(&mut path.path_values));
        let slots = self.slots;
        let mut matched = self.append_pattern(path)?;
        if let Some(predicate) = predicate {
            matched = matched.filter_where(predicate, args)?;
            if let Some(all) = shortest {
                super::range::select_shortest(&mut matched, slots, all, Some(ROW))?;
            }
        }
        let hits = matched.frame.select_exprs(
            std::iter::once(col(ROW))
                .chain(columns.iter().map(|name| col(name)))
                .collect(),
        );
        let mut join = JoinArgs::new(JoinType::Left);
        join.maintain_order = MaintainOrderJoin::LeftRight;
        matched.frame = original
            .join(hits, vec![col(ROW)], vec![col(ROW)], join)
            .drop(&[ROW], true);
        Ok(matched)
    }

    /// Physical slots follow the written pattern, even when the join order
    /// changes, a Node recurs, or a Link has no variable.
    pub(super) fn path_value(
        &mut self,
        graph: &GraphSources,
        hops: usize,
    ) -> Result<GDSExpr, MatchError> {
        use crate::collections::dataframe::{
            concat_list,
            pl::{AnyValue, Scalar, Series},
            record,
        };

        let schema = self.frame.collect_schema()?;
        let first = self.slots.nodes - hops - 1;
        let nodes: Vec<_> = (first..self.slots.nodes)
            .map(|i| node_record(&schema, &format!("n{i}")))
            .collect();
        let relationships = if hops == 0 {
            // A typed empty list lets head(relationships(p)).type resolve
            // even when no Link is read. Only inspect the source schema.
            let node_type = self
                .frame
                .clone()
                .select_exprs(vec![nodes[0].clone().alias("node")])
                .collect_schema()?
                .try_get("node")?
                .clone();
            let endpoint = lit(NULL).cast(node_type);
            let mut links = renamed(graph.links.scan(), "l0")?;
            let edge = relationship(&links.collect_schema()?, "l0_", endpoint.clone(), endpoint)?;
            let dtype = links
                .select_exprs(vec![edge.alias("edge")])
                .collect_schema()?
                .try_get("edge")?
                .clone();
            lit(Scalar::new(
                DataType::List(Box::new(dtype.clone())),
                AnyValue::List(Series::new_empty("".into(), &dtype)),
            ))
        } else {
            let edges = nodes
                .windows(2)
                .enumerate()
                .map(|(i, pair)| {
                    let prefix = format!("l{}_", self.slots.links - hops + i);
                    relationship(&schema, &prefix, pair[0].clone(), pair[1].clone())
                })
                .collect::<PolarsResult<Vec<_>>>()?;
            concat_list(&edges)?
        };
        Ok(record(vec![
            concat_list(&nodes)?.alias("nodes"),
            relationships.alias("relationships"),
        ]))
    }
}
