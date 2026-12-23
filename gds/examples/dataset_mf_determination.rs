//! Run with cargo run -p gds --example dataset_mf_determination.
//! A toy rule about individual encounters. Fit checks whether the rule
//! applies to the records. No event outcomes are used to learn the rule.

use gds::collections::dataframe::col_exact;
use gds::collections::dataset::{model::component::Model, Feature, FormBuilder, Plan, Rows, Table};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut form = FormBuilder::new();
    form.root_sort("animal")?;
    form.sort_under("cat", "animal")?;
    form.sort_under("kitten", "cat")?;
    form.sort_under("dog", "animal")?;
    form.license_sort("kind", "animal")?;
    form.license_flag("startled")?;
    form.license_flag("clawed")?;
    let form = form.build()?;

    let cat = Model::of_sort("is_cat", form, "kind", "cat")?;
    let claws = Feature::additive("may_claw", col_exact("is_cat").and(col_exact("startled")));

    let observations = Table::new("observations")
        .text("kind", ["cat", "dog"])
        .bool("startled", vec![true, false])
        .build_base()?;
    let encounters = || {
        Table::new("encounters")
            .text("animal", ["Felix", "Felix", "Rex", "Visitor"])
            .text("person", ["Pat"; 4])
            .opt_text(
                "kind",
                vec![
                    Some("kitten".into()),
                    Some("kitten".into()),
                    Some("dog".into()),
                    None,
                ],
            )
            .bool("startled", vec![false, true, true, true])
    };
    let cases = encounters().build_base()?;

    // Two rounds. Fit the second rule on the first rule's observations,
    // keeping them separate from the new encounters.
    let classified = Plan::fit_predict(&cat, &observations, &cases)?;
    let classified_observations = classified.meta_frame().predict(&observations)?;
    let prediction = Plan::fit_predict(&claws, &classified_observations, &classified.base())?;

    // The same forecast in a single Plan, with no observed outcome needed.
    let forecast = cat.derive("may_claw", |is_cat| is_cat.and(col_exact("startled")))?;
    let combined = Plan::fit_predict(&forecast, &observations, &cases)?;
    let output = combined.base();
    assert_eq!(output.fingerprint(), prediction.base().fingerprint());

    // After the encounters, compare the rule with illustrative observations.
    // A missing forecast or a missing outcome leaves agreement unknown.
    let agreement = forecast.derive("agrees", |answer| answer.eq(col_exact("clawed")))?;
    let review = agreement.as_model("encounter_review", Plan::from_var("encounters"))?;
    let observed = encounters()
        .opt_bool("clawed", vec![Some(false), Some(false), None, Some(true)])
        .build_base()?;
    let checked = review.process(&observed)?;
    let checked_base = checked.base();
    let evidence = Rows::of_base("encounter", "review", &checked_base);
    let rows = Rows::of_base("encounter", "prediction", &output);
    assert_eq!(evidence.opt_bool("may_claw")?, rows.opt_bool("may_claw")?);
    assert_eq!(
        evidence.opt_bool("agrees")?,
        [Some(true), Some(false), None, None]
    );
    println!("Forecast order: {:?}", combined.meta_frame().review().order);
    println!("Review order: {:?}", review.review().order);
    for ((((animal, person), startled), answer), agrees) in rows
        .text_pairs("animal", "person")?
        .into_iter()
        .zip(rows.bool("startled")?)
        .zip(rows.opt_bool("may_claw")?)
        .zip(evidence.opt_bool("agrees")?)
    {
        let verdict = match agrees {
            Some(true) => "agrees",
            Some(false) => "disagrees",
            None => "unresolved",
        };
        let forecast = match answer {
            Some(true) => "yes",
            Some(false) => "no",
            None => "unknown",
        };
        println!("{animal} with {person} · startled {startled} · may_claw {forecast} · {verdict}");
    }
    Ok(())
}
