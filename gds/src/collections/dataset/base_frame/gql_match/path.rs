//! Named MATCH paths in the Kernel. A Polars record holds two ordered
//! lists so Nodes and Links can have different schemas. The ith Link
//! connects Node i to Node i + 1 in traversal order.
use super::{col, lit, renamed, BindingKind, BoundFrame, GDSExpr, GraphSources, MatchError};

impl BoundFrame {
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
        use super::super::gql_ir::EntityField;
        use crate::collections::dataframe::{
            concat_list,
            pl::{AnyValue, DataType, PolarsResult, Scalar, SchemaRef, Series, NULL},
            record,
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

        let schema = self.frame.collect_schema()?;
        let first = self.slots.nodes - hops - 1;
        let nodes: Vec<_> = (first..self.slots.nodes)
            .map(|i| {
                let prefix = format!("n{i}_");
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
            })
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
