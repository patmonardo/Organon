//! Struct namespace for expressions (py-polars inspired).

use polars::prelude::{lit, AnyValue, DataType, Expr, Field, PlSmallStr, Scalar};
use polars_plan::dsl::{function_expr::StructFunction, FunctionExpr};

#[derive(Debug, Clone)]
pub struct ExprStruct {
    expr: Expr,
}

impl ExprStruct {
    pub fn new(expr: Expr) -> Self {
        Self { expr }
    }

    pub fn expr(&self) -> &Expr {
        &self.expr
    }

    pub fn into_expr(self) -> Expr {
        self.expr
    }

    pub fn field(self, name: &str) -> Expr {
        self.field_by_name(name)
    }

    /// Wildcards and anchored regular expressions can expand into columns.
    pub fn field_by_name(self, name: &str) -> Expr {
        if name == "*" || (name.starts_with('^') && name.ends_with('$')) {
            self.multiple_fields(&[name])
        } else {
            self.field_exact(name)
        }
    }

    /// Select one literal field, even if its name is "*" or "^...$".
    pub fn field_exact(self, name: &str) -> Expr {
        self.expr
            .map_unary(FunctionExpr::StructExpr(StructFunction::FieldByName(
                name.into(),
            )))
    }

    pub fn field_many(self, names: &[&str]) -> Expr {
        self.multiple_fields(names)
    }

    pub fn multiple_fields(self, names: &[&str]) -> Expr {
        // Polars 0.55.2 reinterprets resolved names as selectors. A literal
        // "*" or "^...$" then panics during lowering. Temporarily prefix
        // *every* field so even those names are literals on the second pass.
        let patterns = names.iter().map(|name| match *name {
            "*" => "*".to_owned(),
            s if s.starts_with('^') && s.ends_with('$') => format!("^_{}", &s[1..]),
            s => format!("_{s}"),
        });
        self.expr
            .name()
            .prefix_fields("_")
            .struct_()
            .field_by_names(patterns)
            .name()
            .replace("^_", "", false)
    }

    pub fn field_by_index(self, index: i64) -> Expr {
        self.expr
            .name()
            .prefix_fields("_")
            .struct_()
            .field_by_index(index)
            .name()
            .replace("^_", "", false)
    }

    pub fn unnest(self) -> Expr {
        self.field("*")
    }

    pub fn rename_fields(self, names: &[&str]) -> Expr {
        self.rename_fields_pl(
            &names
                .iter()
                .copied()
                .map(PlSmallStr::from)
                .collect::<Vec<_>>(),
        )
    }

    pub fn rename_fields_pl(self, names: &[PlSmallStr]) -> Expr {
        let template = DataType::Struct(
            names
                .iter()
                .map(|n| Field::new(n.clone(), DataType::Null))
                .collect(),
        );
        crate::collections::dataframe::row_functions::STRUCT_RENAME
            .call(vec![self.expr, lit(Scalar::null(template))])
    }

    pub fn json_encode(self) -> Expr {
        self.expr.struct_().json_encode()
    }

    pub fn drop(self, names: &[&str], strict: bool) -> Expr {
        self.expr.struct_().drop(names.iter().copied(), strict)
    }

    /// Project just these fields. Polars 0.55.2 only has the updating form
    /// of StructEval. Nest the projection there to bind field() and preserve
    /// parent validity, then extract it in the same serializable expression.
    pub fn eval(self, fields: Vec<Expr>) -> Expr {
        const PROJECTION: &str = "__gds_struct_projection";
        let projection = if fields.is_empty() {
            lit(Scalar::new(
                DataType::Struct(vec![]),
                AnyValue::StructOwned(Box::default()),
            ))
        } else {
            polars::lazy::dsl::as_struct(fields)
        }
        .alias(PROJECTION);
        let name = self.expr.clone().meta().output_name();
        let value = self
            .with_fields(vec![projection])
            .struct_()
            .field_by_name(PROJECTION);
        match name {
            Ok(name) => value.alias(name),
            // A selector determines its individual names during expansion.
            Err(_) => value.name().keep(),
        }
    }

    pub fn with_fields(self, fields: Vec<Expr>) -> Expr {
        self.expr.struct_().with_fields(fields)
    }
}
