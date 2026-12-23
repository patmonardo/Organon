//! An in-memory copy of Studio's Supplier seed records (model/examples/studio/suppliers.ts).
//! Run with an optional search followed by the selected supplier IDs.
//!     cargo run -p gds --example dataset_mf_suppliers -- ", OR" alder cedar elm
//!     cargo run -p gds --example dataset_mf_suppliers -- "" birch delta
//! See dataset_mf_suppliers.ml for the HOL Light laws on the sets of IDs.

use gds::collections::dataset::{
    meta_frame::MembershipModel, BaseFrame, Rows, SetOperation, Table,
};

enum SupplierId {}
type Suppliers = MembershipModel<SupplierId>;

fn suppliers() -> Result<BaseFrame, Box<dyn std::error::Error>> {
    let records = [
        (
            "alder",
            "Alder Paper Co.",
            "orders@alder.example",
            "Portland, OR",
        ),
        ("birch", "Birch Bindery", "hello@birch.example", "Salem, OR"),
        ("cedar", "Cedar Print", "print@cedar.example", "Seattle, WA"),
        (
            "delta",
            "Delta Office Supply",
            "sales@delta.example",
            "Tacoma, WA",
        ),
        ("elm", "Elm Stationery", "orders@elm.example", "Eugene, OR"),
        ("fir", "Fir Packaging", "orders@fir.example", "Bend, OR"),
    ];
    Ok(Table::new("supplier")
        .text("id", records.map(|r| r.0))
        .text("name", records.map(|r| r.1))
        .text("email", records.map(|r| r.2))
        .text("address", records.map(|r| r.3))
        .build_base()?)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let query = args.next().unwrap_or_else(|| ", OR".into());
    let mut ids: Vec<_> = args.collect();
    if ids.is_empty() {
        ids = ["alder", "cedar", "elm"].map(String::from).into();
    }

    let directory = suppliers()?;
    let selected = Table::new("shortlist").text("id", ids).build_base()?;
    let shortlist = Suppliers::fit("id", &directory, &selected)?;
    let matches = directory.search_text(&["name", "email", "address"], &query)?;
    let matching = Suppliers::fit("id", &directory, &matches)?;
    let both = shortlist.combine(SetOperation::Intersection, &matching)?;
    let result = both.predict(&directory)?;
    // Restricting the Base before prediction must give the same supplier IDs.
    assert_eq!(
        result.node().text_keys("id")?,
        shortlist.predict(&matches)?.node().text_keys("id")?
    );

    println!(
        "{} suppliers, {} shortlisted, {} matching {query:?}, {} in both",
        directory.row_count(),
        selected.row_count(),
        matches.row_count(),
        result.row_count()
    );
    let rows = Rows::of_base("supplier", "shortlist", &result);
    for (name, email) in rows.text_pairs("name", "email")? {
        println!("{name} <{email}>");
    }
    Ok(())
}
