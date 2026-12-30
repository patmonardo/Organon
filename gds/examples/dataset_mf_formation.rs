//! One case of overlapping inclusion from the Kośa workbook on Dhātu 1.18.
//! Run with cargo run -p gds --example dataset_mf_formation
use gds::collections::dataset::{
    core::taxonomy::Taxonomy, format_featstruct, meta_frame::MetaFrame, parse_featstruct,
    FeatValue, MeaningSchema, Model, ModelSpec, Plan, Rows, Table,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // A small interpretive model. The two inclusions of avijñapti are premises.
    let types = Taxonomy::from_edges(
        [
            ("FormBase", "Dharma"),
            ("DharmaPrinciple", "Dharma"),
            ("Eye", "FormBase"),
            ("Feeling", "DharmaPrinciple"),
            ("Avijnapti", "FormBase"),
            ("Avijnapti", "DharmaPrinciple"),
        ]
        .map(|(specific, general)| (specific.to_owned(), general.to_owned())),
    )?;

    // Two descriptions concern one dharma. Ask the Form before seeing rows.
    let form = MeaningSchema::new()
        .with_taxonomy(types)
        .sort("by_base", "Dharma")
        .sort("by_principle", "Dharma")
        .sort("kind", "Dharma")
        .agree("by_base", "by_principle")
        .agree("kind", "by_base");
    let mark = parse_featstruct("[by_base='FormBase', by_principle='DharmaPrinciple']").unwrap();
    let typed = form.discriminate(&mark)?;
    println!("Proposed    {}", format_featstruct(typed.mark()));
    println!("Determined  {}", format_featstruct(typed.determined()));
    let reading = typed.at("kind").unwrap();
    let Some(FeatValue::Text(sort)) = reading.determined else {
        return Err("the descriptions did not determine a sort".into());
    };
    assert_eq!(sort, "Avijnapti");
    println!("Sorts       {:?}", reading.sorts);

    // Use the determined sort as one row predicate. Plan can check this
    // judgment against the Form independently of the Feature's computation.
    let model = Model::of_sort("overlap", form.clone(), "kind", sort)?;
    let meta = MetaFrame::build(
        ModelSpec::features("inclusion"),
        None,
        vec![model.as_feature("in_both")?],
        Plan::from_var("cases"),
    )?
    .with_schema(form);
    let predicate = meta.discriminate("in_both")?;
    println!("Predicate   {}", format_featstruct(predicate.mark()));

    let names = ["Eye", "Feeling", "Avijnapti"];
    let cases = Table::new("cases").text("kind", names).build_base()?;
    let stage = meta.process(&cases)?;
    let warrant = stage.judgment_warrant("in_both")?;
    let evidence = warrant
        .judgment
        .evaluation
        .as_ref()
        .map_err(String::as_str)?;
    assert!(evidence.disagreements.is_empty());
    let answers = Rows::of_base("example", "cases", &stage.base()).opt_bool("in_both")?;
    assert_eq!(answers, [Some(false), Some(false), Some(true)]);
    for (case, answer) in names.iter().zip(answers) {
        println!("{case:<12}{}", answer.unwrap());
    }
    Ok(())
}
