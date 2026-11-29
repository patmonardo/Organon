//! Write Parquet, then select a row and columns before collecting.
//! cargo run -p gds --example dataset_bf_parquet_rows
use gds::collections::dataframe::{col, GDSDataFrame, GDSLazyFrame};
use gds::collections::io::parquet;
use gds::tbl_def;
use gds::collections::dataframe::pl::PlRefPath;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path =
        std::env::temp_dir().join(format!("organon-parquet-{}.parquet", uuid::Uuid::new_v4()));
    let table = tbl_def!(
        (id: ["a", "b", "c"]),
        (title: ["Model", "Feature", "Plan"]),
        (description: ["first", "second", "third"]),
    )?;
    parquet::write_table(&path, &table)?;
    drop(table);
    println!("Wrote three rows to {}", path.display());

    // Build a file-backed query. Do not read_table() and then slice in memory.
    let scan = GDSLazyFrame::new(parquet::scan_table(PlRefPath::new(path.to_string_lossy()))?);
    let offset = 2; // Zero-based: 0 = first, 1 = second, 2 = third.
    let selected = scan.select_exprs(vec![col("id"), col("title")]).slice(offset, 1);
    println!("Query: read one row at offset {offset}, returning only id and title");
    let result = GDSDataFrame::new(selected.collect()?);
    if result.row_count() == 0 {
        println!("No row at offset {offset}");
    } else {
        println!("Row: {:?}", result.row(0)?);
    }
    println!("Polars can push the column selection and slice into the scan; Parquet still reads in column/page units.");
    Ok(())
}
