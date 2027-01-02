//! The expression catalog is a typed Polars literal. Its schema stays the
//! same for an empty category, a zero-argument function and a saved Path.
use crate::collections::dataframe::{
    lit,
    pl::{AnyValue, DataType, Field, NamedFrom, Scalar, Series},
    GDSExpr,
};

mod entries;

struct Function {
    name: &'static str,
    category: &'static str,
    builder: &'static str,
    description: &'static str,
    parameters: &'static [Parameter],
    output: Output,
    examples: &'static [&'static str],
}

struct Parameter {
    name: &'static str,
    kind: &'static str,
    description: &'static str,
    required: bool,
}

struct Output {
    kind: &'static str,
    description: &'static str,
    item: Option<&'static str>,
}

fn record(fields: &[Field], values: Vec<AnyValue<'static>>) -> AnyValue<'static> {
    AnyValue::StructOwned(Box::new((values, fields.to_vec())))
}

fn records(fields: &[Field], values: &[AnyValue<'static>]) -> Series {
    Series::from_any_values_and_dtype("".into(), values, &DataType::Struct(fields.to_vec()), true)
        .expect("static function catalog must match its record schema")
}

/// Discover native FlowQuery expressions by exact category (scalar, predicate
/// or aggregate). None lists all three. The key is (category, name).
///
/// UNWIND the result to read name, category, builder, description, parameters,
/// output and examples. Parameters describe the query arguments in order.
/// The Rust builder can also need a binding name, schema, zone or closure.
pub fn gql_functions(category: Option<&str>) -> GDSExpr {
    use AnyValue::{Boolean, List, String};
    let text = |name: &str| Field::new(name.into(), DataType::String);
    let parameter = [
        text("name"),
        text("description"),
        text("type"),
        Field::new("required".into(), DataType::Boolean),
    ];
    let item = [text("type")];
    let output = [
        text("type"),
        text("description"),
        Field::new("items".into(), DataType::Struct(item.to_vec())),
    ];
    let function = [
        text("name"),
        text("category"),
        text("builder"),
        text("description"),
        Field::new(
            "parameters".into(),
            DataType::List(Box::new(DataType::Struct(parameter.to_vec()))),
        ),
        Field::new("output".into(), DataType::Struct(output.to_vec())),
        Field::new(
            "examples".into(),
            DataType::List(Box::new(DataType::String)),
        ),
    ];
    let mut rows = Vec::new();
    for f in entries::EXPRESSIONS {
        if category.is_some_and(|c| c != f.category) {
            continue;
        }
        let parameters: Vec<_> = f
            .parameters
            .iter()
            .map(|p| {
                record(
                    &parameter,
                    vec![
                        String(p.name),
                        String(p.description),
                        String(p.kind),
                        Boolean(p.required),
                    ],
                )
            })
            .collect();
        let items = f
            .output
            .item
            .map_or(AnyValue::Null, |kind| record(&item, vec![String(kind)]));
        rows.push(record(
            &function,
            vec![
                String(f.name),
                String(f.category),
                String(f.builder),
                String(f.description),
                List(records(&parameter, &parameters)),
                record(
                    &output,
                    vec![String(f.output.kind), String(f.output.description), items],
                ),
                List(Series::new("".into(), f.examples)),
            ],
        ));
    }
    lit(Scalar::new_list(records(&function, &rows)))
}
