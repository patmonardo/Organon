//! Types, property constraints and endpoint direction delimit a Link.

use super::component::Link;
use super::object::LinkObject;
use crate::collections::dataframe::{pl::PolarsResult, GDSExpr};

impl Link {
    /// FQ Relationship.types: any listed type may match. An empty list leaves
    /// the computation unrestricted. Each row uses `_type`, falling back to `kind`.
    pub fn of_types(self, types: &[&str]) -> Self {
        Self::new(LinkObject::of_types(self.into_lazyframe(), types))
    }

    /// Equality on a stored property in this computation's column vocabulary.
    /// Uses the same primitive comparison policy as Node constraints.
    pub fn with_property_constraint(self, name: &str, value: GDSExpr) -> PolarsResult<Self> {
        Ok(Self::new(LinkObject::with_property_constraint(
            self.into_lazyframe(),
            name,
            &value,
        )?))
    }

    /// FQ Relationship.anchorSide: select incident Links in one traversal
    /// direction without swapping their stored source and target columns.
    pub fn at_endpoint(
        self,
        id: &str,
        direction: crate::collections::dataset::base_frame::gql_ir::Direction,
    ) -> Self {
        Self::new(LinkObject::at_endpoint(
            self.into_lazyframe(),
            id,
            direction,
        ))
    }
    pub fn with_properties(self, properties: Vec<GDSExpr>) -> Self {
        Self::new(self.into_lazyframe().with_columns_exprs(properties))
    }
}
