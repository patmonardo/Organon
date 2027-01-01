//! Graph entity functions are resolved against the binding, separately from individual
//! properties. The authored reference disappears before the plan is saved.
use super::BindingKind;
use crate::collections::dataframe::{
    col, concat_list, lit,
    pl::{AnyValue, DataType, PolarsError, PolarsResult, Scalar, SchemaRef, Series, NULL},
    record, when, GDSDataFrame, GDSExpr,
};
use crate::collections::dataset::{link::object::LinkObject, node::object::LABEL_COLUMNS};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum EntityField {
    Id,
    Labels,
    Type,
    Properties,
}

impl BindingKind {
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

impl EntityField {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::Labels => "labels",
            Self::Type => "type",
            Self::Properties => "properties",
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
        let op = match function {
            "id" => Self::Id,
            "labels" => Self::Labels,
            "type" => Self::Type,
            "properties" => Self::Properties,
            _ => return None,
        };
        Some((op, alias))
    }

    pub(crate) fn check(self, kind: BindingKind) -> PolarsResult<()> {
        if matches!(
            (self, kind),
            (
                Self::Id | Self::Properties,
                BindingKind::Node | BindingKind::Link
            ) | (Self::Labels, BindingKind::Node)
                | (Self::Type, BindingKind::Link)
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
            Self::Type => LinkObject::kind_expr_at(schema, prefix)
                .unwrap_or_else(|| lit(NULL).cast(DataType::String)),
            Self::Properties => {
                let fields: Vec<_> = schema
                    .iter_names()
                    .filter_map(|column| {
                        let name = column.strip_prefix(prefix)?;
                        kind.is_graph_property(name)
                            .then(|| col(column).alias(name))
                    })
                    .collect();
                if fields.is_empty() {
                    lit(Scalar::new(
                        DataType::Struct(vec![]),
                        AnyValue::StructOwned(Box::default()),
                    ))
                } else {
                    record(fields)
                }
            }
            Self::Labels => {
                let mut labels = lit(Scalar::new(
                    DataType::List(Box::new(DataType::String)),
                    AnyValue::List(Series::new_empty("".into(), &DataType::String)),
                ));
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
