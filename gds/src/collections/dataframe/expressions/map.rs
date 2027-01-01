//! Kernel property Maps use ordered, checked lists of string-keyed entries.
//! Polars 0.55.2 has no native Map dtype.
use crate::collections::dataframe::{list_ns, row_functions};
use polars::prelude::Expr;

#[derive(Debug, Clone)]
pub struct ExprMap {
    expr: Expr,
}

impl ExprMap {
    pub fn new(expr: Expr) -> Self {
        Self { expr }
    }

    pub fn expr(&self) -> &Expr {
        &self.expr
    }

    pub fn into_expr(self) -> Expr {
        self.expr
    }

    /// Validate even when a raw list of entries was supplied directly.
    pub fn entries(self) -> Expr {
        list_ns(self.expr).to_map()
    }

    pub fn keys(self) -> Expr {
        self.entries()
            .list()
            .eval(Expr::Element.struct_().field_by_name("key"))
    }

    pub fn values(self) -> Expr {
        self.entries()
            .list()
            .eval(Expr::Element.struct_().field_by_name("value"))
    }

    pub fn len(self) -> Expr {
        self.entries().list().len()
    }

    pub fn contains_key(self, key: Expr) -> Expr {
        self.keys().list().contains(key, true)
    }

    /// A missing key and a present null both yield null. Use contains_key
    /// to distinguish them. Keep the lookup key local to its owning row.
    pub fn get(self, key: Expr) -> Expr {
        let name = self.expr.clone().meta().output_name();
        let pairs = row_functions::LIST_SCOPE.call(vec![self.entries(), key]);
        let entry = Expr::Element.struct_().field_by_name("item");
        let needle = Expr::Element.struct_().field_by_name("row");
        let matches = entry.struct_().field_by_name("key").eq(needle);
        let value = pairs
            .list()
            .eval(Expr::Element.filter(matches))
            .list()
            .first()
            .struct_()
            .field_by_name("item")
            .struct_()
            .field_by_name("value");
        // Extracting a Struct field otherwise names every lookup "value".
        match name {
            Ok(name) => value.alias(name),
            Err(_) => value.name().keep(),
        }
    }
}
