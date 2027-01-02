//! Graph entity functions are resolved against the binding, separately from individual
//! properties. The authored reference disappears before the plan is saved.
use super::{super::source_provider::EndpointSide, BindingKind};
use crate::collections::dataframe::{
    col, concat_list, lit,
    pl::{
        AnyValue, DataType, FunctionOptions, LazySerde, PolarsError, PolarsResult, Scalar,
        SchemaRef, Series, NULL,
    },
    record, when, GDSDataFrame, GDSExpr,
};
use crate::collections::dataset::{link::object::LinkObject, node::object::LABEL_COLUMNS};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum EntityField {
    Value,
    Id,
    Identity,
    Labels,
    StartNode,
    EndNode,
    Type,
    Properties,
    Keys,
}

impl BindingKind {
    // The same tuple drives open traversal and entity comparisons. JSON
    // preserves nullable Link namespaces and arbitrary characters in IDs.
    pub(crate) fn identity_key(self, schema: &SchemaRef, prefix: &str) -> GDSExpr {
        use crate::collections::dataframe::struct_ns;
        let fields = match self {
            Self::Node => {
                let graph = super::super::source_access::namespace_expr(schema, prefix, None)
                    .unwrap_or_else(|| lit("virtual"));
                vec![
                    graph.alias("graph"),
                    col(&format!("{prefix}id")).alias("id"),
                ]
            }
            Self::Link => {
                let [graph, kind, id] = LinkObject::identity_columns(schema, prefix);
                vec![graph.alias("graph"), kind.alias("type"), id.alias("id")]
            }
            Self::Record => unreachable!("records have no graph identity"),
        };
        struct_ns(record(fields)).json_encode()
    }

    /// Flat graph Frames reserve underscore columns for provider metadata.
    /// Keep whole-record reads and replaceProperties on the same vocabulary.
    pub(crate) fn is_graph_property(self, name: &str) -> bool {
        name != "id"
            && !name.starts_with('_')
            && match self {
                Self::Node => !matches!(name, "label" | "labels"),
                Self::Link => !matches!(name, "source" | "target" | "kind"),
                Self::Record => false,
            }
    }
}

fn empty_strings() -> GDSExpr {
    lit(Scalar::new(
        DataType::List(Box::new(DataType::String)),
        AnyValue::List(Series::new_empty("".into(), &DataType::String)),
    ))
}

impl EntityField {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Value => "value",
            Self::Id => "id",
            Self::Identity => "identity",
            Self::Labels => "labels",
            Self::StartNode => "startNode",
            Self::EndNode => "endNode",
            Self::Type => "type",
            Self::Properties => "properties",
            Self::Keys => "keys",
        }
    }

    // Ordinary columns have the form variable.property. Keep the marker
    // unqualified so neither a dotted property nor a provider filter can
    // masquerade as a metadata call.
    pub(crate) fn column(self, alias: &str) -> GDSExpr {
        col(&self.key(alias))
    }

    pub(crate) fn key(self, alias: &str) -> String {
        format!("$entity:{}:{alias}", self.name())
    }

    pub(crate) fn parse(name: &str) -> Option<(Self, &str)> {
        let (function, alias) = name.strip_prefix("$entity:")?.split_once(':')?;
        if alias.is_empty() || alias.contains('.') {
            return None;
        }
        Some((Self::from_name(function)?, alias))
    }

    fn from_name(function: &str) -> Option<Self> {
        Some(match function {
            "value" => Self::Value,
            "id" => Self::Id,
            "identity" => Self::Identity,
            "labels" => Self::Labels,
            "startNode" => Self::StartNode,
            "endNode" => Self::EndNode,
            "type" => Self::Type,
            "properties" => Self::Properties,
            "keys" => Self::Keys,
            _ => return None,
        })
    }

    // Preserve the operand in the authored expression for list binding and
    // lineage. BaseFrame replaces the call before Polars plans the query.
    const CALL_PREFIX: &'static str = "organon.gql.entity.";

    pub(crate) fn apply(self, value: GDSExpr) -> GDSExpr {
        self.call(vec![value])
    }

    pub(crate) fn property_or_null(value: GDSExpr, name: &str) -> GDSExpr {
        Self::Properties.call(vec![value, lit(name.to_owned())])
    }

    fn call(self, input: Vec<GDSExpr>) -> GDSExpr {
        GDSExpr::AnonymousFunction {
            input,
            function: LazySerde::Named {
                name: format!("{}{}", Self::CALL_PREFIX, self.name()),
                payload: None,
                value: None,
            },
            options: FunctionOptions::elementwise(),
            fmt_str: Box::new(self.name().into()),
        }
    }

    pub(crate) fn parse_call(expr: &GDSExpr) -> Option<(Self, &GDSExpr, Option<&str>)> {
        let GDSExpr::AnonymousFunction {
            input,
            function:
                LazySerde::Named {
                    name,
                    payload: None,
                    value: None,
                },
            options,
            ..
        } = expr
        else {
            return None;
        };
        let op = Self::from_name(name.strip_prefix(Self::CALL_PREFIX)?)?;
        if *options != FunctionOptions::elementwise() || op == Self::Identity {
            return None;
        }
        match input.as_slice() {
            [value] => Some((op, value, None)),
            [value, GDSExpr::Literal(key)] if op == Self::Properties => {
                Some((op, value, Some(key.extract_str()?)))
            }
            _ => None,
        }
    }

    /// Stored direction of the Link, independent of its traversal.
    pub(crate) fn endpoint(self) -> Option<EndpointSide> {
        match self {
            Self::StartNode => Some(EndpointSide::Source),
            Self::EndNode => Some(EndpointSide::Target),
            _ => None,
        }
    }

    pub(crate) fn check(self, kind: BindingKind) -> PolarsResult<()> {
        if matches!(
            (self, kind),
            (
                Self::Value | Self::Id | Self::Identity | Self::Properties | Self::Keys,
                BindingKind::Node | BindingKind::Link
            ) | (Self::Labels, BindingKind::Node)
                | (
                    Self::Type | Self::StartNode | Self::EndNode,
                    BindingKind::Link
                )
        ) {
            return Ok(());
        }
        Err(PolarsError::InvalidOperation(
            format!("{}() cannot read a {kind:?} binding", self.name()).into(),
        ))
    }

    /// Re-evaluate a single captured binding with the same rules as MATCH.
    pub(crate) fn read(
        self,
        row: &GDSDataFrame,
        kind: BindingKind,
        name: &str,
    ) -> PolarsResult<Series> {
        // The Link snapshot witnesses an endpoint by its stored ID.
        // MATCH supplies the joined Node record in the projected value.
        if let Some(side) = self.endpoint() {
            return row.get_column(side.column());
        }
        let expr = self.expression(row.dataframe().schema(), "", kind)?;
        row.select(&[expr.alias(name)])?.get_column(name)
    }

    pub(crate) fn expression(
        self,
        schema: &SchemaRef,
        prefix: &str,
        kind: BindingKind,
    ) -> PolarsResult<GDSExpr> {
        let id = col(&format!("{prefix}id"));
        let value = match self {
            Self::Id => return Ok(id),
            // A captured binding supplies its original flat record. In a
            // projection, MATCH also attaches the joined endpoints of Links.
            Self::Value => record(
                schema
                    .iter_names()
                    .filter_map(|column| {
                        column
                            .strip_prefix(prefix)
                            .map(|name| col(column).alias(name))
                    })
                    .collect(),
            ),
            Self::Identity => kind.identity_key(schema, prefix),
            Self::StartNode | Self::EndNode => {
                return Err(PolarsError::InvalidOperation(
                    format!("{}() requires a joined Link", self.name()).into(),
                ))
            }
            Self::Type => LinkObject::kind_expr_at(schema, prefix)
                .unwrap_or_else(|| lit(NULL).cast(DataType::String)),
            Self::Properties | Self::Keys => {
                let fields: Vec<_> = schema
                    .iter_names()
                    .filter_map(|column| {
                        let name = column.strip_prefix(prefix)?;
                        kind.is_graph_property(name).then(|| {
                            if self == Self::Keys {
                                // A null graph property is absent. Only inspect
                                // validity, so fields need no common value type.
                                when(col(column).is_not_null())
                                    .then(lit(name.to_owned()))
                                    .otherwise(lit(NULL))
                            } else {
                                col(column).alias(name)
                            }
                        })
                    })
                    .collect();
                if self == Self::Keys {
                    if fields.is_empty() {
                        empty_strings()
                    } else {
                        concat_list(&fields)?.list().drop_nulls()
                    }
                } else if fields.is_empty() {
                    lit(Scalar::new(
                        DataType::Struct(vec![]),
                        AnyValue::StructOwned(Box::default()),
                    ))
                } else {
                    record(fields)
                }
            }
            Self::Labels => {
                let mut labels = empty_strings();
                // As in NodeValue::labels, null falls through but [] wins.
                for key in LABEL_COLUMNS.into_iter().rev() {
                    let name = format!("{prefix}{key}");
                    let item = col(&name);
                    let list = match schema.get(&name) {
                        Some(DataType::String) => concat_list(std::slice::from_ref(&item))?,
                        Some(DataType::List(inner)) if **inner == DataType::String => {
                            item.clone().list().drop_nulls()
                        }
                        _ => continue,
                    };
                    labels = when(item.is_not_null()).then(list).otherwise(labels);
                }
                labels
            }
        };
        Ok(when(id.is_not_null()).then(value).otherwise(lit(NULL)))
    }
}
