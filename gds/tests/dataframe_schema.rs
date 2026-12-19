use gds::collections::catalog::CollectionsSchema;
use gds::dataframe::prelude::*;
use gds::types::ValueType;

#[test]
fn strict_construction_rejects_unresolved_types_without_mutating_fields() -> Result<(), SchemaError>
{
    assert!(matches!(
        Schema::from_pairs([("x", "unknown")], true),
        Err(SchemaError::UnresolvedDtype(_))
    ));
    let draft = Schema::from_pairs([("x", "unknown")], false)?;
    let unresolved = DataType::List(Box::new(draft.get("x").unwrap().clone()));
    let mut checked = Schema::from_pairs([("x", DataType::Null)], true)?;
    assert!(matches!(
        checked.insert("x", unresolved, true),
        Err(SchemaError::UnresolvedDtype(_))
    ));
    assert_eq!(checked.get("x"), Some(&DataType::Null));
    Ok(())
}

#[test]
fn field_order_literal_names_and_nested_types_survive_without_rows(
) -> Result<(), Box<dyn std::error::Error>> {
    let schema = Schema::from_pairs(
        [
            ("z", DataType::Array(Box::new(DataType::Int64), 2)),
            ("*", DataType::List(Box::new(DataType::Boolean))),
        ],
        true,
    )?;
    assert_eq!(schema.names(), ["z", "*"]);
    assert_eq!(
        schema.resolve(&dtype_of(col_exact("*")).list().inner_dtype())?,
        DataType::Boolean
    );
    assert_eq!(
        schema.resolve(&dtype_of(col("z")).arr().inner_dtype())?,
        DataType::Int64
    );
    assert!(schema.resolve(&dtype_of(col("missing"))).is_err());
    let mut lazy = schema.to_lazyframe();
    assert_eq!(Schema::from_lazy(&mut lazy)?, schema);
    let prepared = lazy.prepare()?;
    assert_eq!(Schema::from_ir(prepared.optimized()), schema);
    assert_eq!(Schema::from_frame(&prepared.collect_frame()?), schema);
    Ok(())
}

#[test]
fn catalog_inspection_distinguishes_changed_missing_and_preserved_types() -> Result<(), SchemaError>
{
    let schema = Schema::from_pairs(
        [
            ("bytes", DataType::Binary),
            ("pair", DataType::Array(Box::new(DataType::Int64), 2)),
            ("prices", DataType::List(Box::new(DataType::Int64))),
            ("amount", DataType::Decimal(12, 2)),
        ],
        true,
    )?;
    let fields = CollectionsSchema::project_types(&schema);
    assert_eq!(
        fields.iter().map(|f| f.name.clone()).collect::<Vec<_>>(),
        schema.names()
    );
    assert_eq!(fields[0].value_type, ValueType::ByteArray);
    assert_eq!(
        fields[0].reconstructed,
        Some(DataType::List(Box::new(DataType::Int8)))
    );
    assert_eq!(fields[1].reconstructed, None);
    assert!(fields[2].preserves_dtype());
    assert_eq!(fields[3].reconstructed, Some(DataType::Decimal(38, 0)));
    assert!(!fields[3].preserves_dtype());
    Ok(())
}
