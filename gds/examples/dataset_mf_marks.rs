//! Model, Feature and Plan as three forms of Judgment in “Rose picked a rose.”
//! Run with cargo run --locked -p gds --example dataset_mf_marks
use gds::collections::dataset::{
    core::taxonomy::Taxonomy, format_featstruct, Concept, Feature, FeatureFrames, Grounded,
    InfiniteJudgment, Judgment, JudgmentOfExistence, MeaningSchema, Model, Plan, Rows,
    SetOperation, Syllogism, Table,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The reader supplies a grammatical analysis. Each row is one occurrence.
    let words = ["Rose", "picked", "a", "rose"];
    let tags = ["ProperNoun", "Verb", "Determiner", "CommonNoun"];
    let tokens = Table::new("tokens")
        .text("word", words)
        .text("tag", tags)
        .build_base()?;

    // Model gives the terms their relations. Both kinds of noun fall under Noun.
    let sorts = Taxonomy::from_edges(
        [
            ("ProperNoun", "Noun"),
            ("CommonNoun", "Noun"),
            ("Noun", "Word"),
            ("Verb", "Word"),
            ("Determiner", "Word"),
            ("Red", "Colour"),
        ]
        .map(|(specific, general)| (specific.into(), general.into())),
    )?;
    let form = MeaningSchema::new()
        .with_taxonomy(sorts)
        .sort("tag", "Word")
        .sort("colour", "Colour");
    let proper = Model::of_sort("is_proper", form.clone(), "tag", "ProperNoun")?;
    let common = Model::of_sort("is_common", form.clone(), "tag", "CommonNoun")?;
    let noun = Model::of_sort("is_noun", form.clone(), "tag", "Noun")?;

    // Judgment of Existence. Keep the first occurrence fixed, vary its mark.
    let as_proper = proper.sort_judgment()?;
    let as_common = common.sort_judgment()?;
    assert!(as_proper.test(tags[0])?);
    assert!(!as_common.test(tags[0])?);

    // Take the grammatical sort itself as subject. Nothing here assigns
    // a colour to the ink, the person or the flower.
    let colour = Model::of_sort("is_colour", form.clone(), "colour", "Colour")?;
    let positive = as_proper.judge_as(&noun.sort_judgment()?)?;
    let negative = as_proper.judge_as(&as_common)?;
    let unrelated = as_proper.judge_as(&colour.sort_judgment()?)?;
    let identity = as_proper.judge_as(&as_proper)?;
    assert_eq!(positive, Some(JudgmentOfExistence::Positive));
    assert_eq!(
        negative,
        Some(JudgmentOfExistence::Negative {
            genera: ["Noun".into()].into()
        })
    );
    assert_eq!(
        unrelated,
        Some(JudgmentOfExistence::Infinite(InfiniteJudgment::Negative {
            subject_sphere: "Word".into(),
            predicate_sphere: "Colour".into(),
        }))
    );
    assert_eq!(
        identity,
        Some(JudgmentOfExistence::Infinite(InfiniteJudgment::Positive))
    );

    // Feature · Concept as such. What can this operation determine?
    let predicate = as_proper.as_feature("is_proper");
    let proposal = predicate.feature.conceive();
    assert_eq!(proposal.read_columns(), ["tag"]);
    assert_eq!(proposal.added_columns(), ["is_proper"]);

    // The Feature must carry the same mark that the Model licensed.
    let model = proper.conceive();
    let mark = Model::judge(
        model.mark.ok_or("missing sort mark")?,
        model.form.ok_or("missing Form")?,
    )?;
    assert_eq!(mark.scope(), &form);
    assert_eq!(predicate.featstruct.as_ref(), Some(mark.ground()));

    let sorts = Model::infer(mark, "tag")?;
    assert_eq!(
        sorts.conclusion(),
        &["ProperNoun".into(), "Noun".into(), "Word".into()].into()
    );

    // Author the operation before seeing any rows.
    // The union computes an answer. Its mark lets the Form check that answer.
    let either = proper
        .combine(SetOperation::Union, &common, "is_noun")?
        .with_row_mark(noun.essence.clone().ok_or("missing noun mark")?);

    // Plan keeps the two grounds separate. A premise that does not hold
    // leaves its conclusion open, even when the other premise establishes it.
    let plan = Plan::from_var("tokens")
        .infer_subsort("is_proper", "Noun", "via_proper")
        .infer_subsort("is_common", "Noun", "via_common");
    let frame = either.as_model("grammar", plan)?;
    let stage = frame.process(&tokens)?;
    for name in ["is_proper", "is_common", "is_noun"] {
        let warrant = Plan::judge(&stage, name)?;
        let evidence = warrant
            .ground()
            .judgment
            .evaluation
            .as_ref()
            .map_err(String::as_str)?;
        assert!(evidence.disagreements.is_empty());
    }
    // Judgment of Reflection. Keep the mark fixed, vary the subject.
    let names = Feature::judge(&stage, "is_proper")?;
    let scope = names.scope();
    assert_eq!(scope.mode, stage.mode());
    let applied = scope.feature.ok_or("missing Feature in this stage")?;
    assert_eq!(applied.name, proposal.name);
    assert_eq!(applied.read_columns(), proposal.read_columns());
    assert_eq!(scope.plan.ok_or("missing Plan")?.steps.len(), 2);
    assert_eq!(names.ground().judgment.feature, "is_proper");
    assert_eq!(names.singular(0)?, Some(true));
    assert_eq!(names.singular(3)?, Some(false));
    assert_eq!(names.particular(), Some(true));
    assert_eq!(names.universal(), Some(false));

    // Synthesis retains the two judgments. Check the inferred extension
    // against the column the authored operation actually produced.
    let kinds = Feature::judge(&stage, "is_common")?;
    let union = Feature::infer(names, (SetOperation::Union, kinds))?;
    let names = union.premise();
    assert_eq!(names.singular(3)?, Some(false));
    let (_, kinds) = union.mediation();
    assert_eq!(kinds.singular(3)?, Some(true));
    assert_eq!(union.conclusion()[3], Some(true));

    let features = FeatureFrames::from_materialization(&stage);
    let mut providers: Vec<_> = features.dependencies.above(&"is_noun".to_owned()).collect();
    providers.sort();
    assert_eq!(providers, ["is_common", "is_proper"]);
    // Judgment of Necessity. Inspect what the current Plan actually established.
    let necessity = stage.plan_necessity();
    let rule = necessity.categorical("via_proper")?;
    let via_name = Plan::infer(Plan::judge(&stage, "is_proper")?, "via_proper")?;
    let via_kind = Plan::infer(Plan::judge(&stage, "is_common")?, "via_common")?;
    let by_name = via_name.conclusion();
    let by_kind = via_kind.conclusion();
    let division = necessity.disjunctive(&["via_proper", "via_common"])?;
    let repeated = necessity.disjunctive(&["via_proper", "via_proper"])?;
    assert!(division.partitions_species());
    assert!(repeated.overlap.contains("ProperNoun"));
    assert!(repeated.uncovered.contains("CommonNoun"));

    let output = stage.base();
    let rows = Rows::of_base("example", "tokens", &output);
    let nouns = rows.bool("is_noun")?;
    let via_proper = (0..words.len())
        .map(|i| by_name.conclusion(i))
        .collect::<Result<Vec<_>, _>>()?;
    let via_common = (0..words.len())
        .map(|i| by_kind.conclusion(i))
        .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(nouns, [true, false, false, true]);
    assert!(union
        .conclusion()
        .iter()
        .copied()
        .eq(nouns.iter().copied().map(Some)));
    assert_eq!(via_proper, [Some(true), None, None, None]);
    assert_eq!(via_common, [None, None, None, Some(true)]);

    if std::env::args().nth(1).as_deref() == Some("--json") {
        // Test membership under the taxonomy independently of the proposed union.
        let classified = noun
            .derive("in_genus", |x| x)?
            .as_model("genus", Plan::from_var("tokens"))?
            .predict(&tokens)?;
        let genus = Rows::of_base("example", "tokens", &classified).bool("in_genus")?;
        let left = rows.bool("is_proper")?;
        let right = rows.bool("is_common")?;
        let observations: Vec<_> = words
            .iter()
            .enumerate()
            .map(|(i, word)| {
                serde_json::json!({
                    "id": format!("{}@{}", word, i + 1),
                    "marks": {"Noun": genus[i], "ProperNoun": left[i], "CommonNoun": right[i]},
                })
            })
            .collect();
        println!("{}", serde_json::to_string(&observations)?);
        return Ok(());
    }

    let show = |value| match value {
        Some(true) => "true",
        Some(false) => "false",
        None => "—",
    };
    println!("Model · Judgment of Existence");
    println!(
        "Rose     {}   {}",
        format_featstruct(as_proper.mark()),
        as_proper.test(tags[0])?
    );
    println!(
        "Rose     {}   {}",
        format_featstruct(as_common.mark()),
        as_common.test(tags[0])?
    );
    println!("\nNow take ProperNoun itself as subject");
    for (predicate, result) in [
        ("Noun", positive),
        ("CommonNoun", negative),
        ("Colour", unrelated),
        ("ProperNoun", identity),
    ] {
        println!("{predicate:12} {:?}", result.ok_or("open judgment")?);
    }
    println!("\nFeature · Judgment of Reflection over the four tokens");
    println!(
        "This token (Rose) is a proper noun   {}",
        show(names.singular(0)?)
    );
    println!(
        "This token (rose) is a proper noun   {}",
        show(names.singular(3)?)
    );
    println!(
        "Some but not all are proper nouns    {}",
        show(names.particular())
    );
    println!(
        "All are proper nouns                 {}",
        show(names.universal())
    );
    println!("\nPlan · Judgment of Necessity");
    println!(
        "Categorical    {} is a kind of {}.",
        rule.specific_sort, rule.general_sort
    );
    println!(
        "Hypothetical   If {} holds, {} follows. The first token warrants it ({}).",
        rule.premise,
        rule.general_sort,
        show(by_name.conclusion(0)?)
    );
    println!(
        "Disjunctive    Do the branches divide the declared species of {}? {}",
        division.genus,
        division.partitions_species()
    );
    println!(
        "Repeating the first branch covers {:?} twice and misses {:?}.",
        repeated.overlap, repeated.uncovered
    );
    println!("A bare {} tag leaves the species open.", division.genus);
    println!(
        "\nis_proper   {}",
        format_featstruct(sorts.premise().mark())
    );
    println!(
        "is_noun     {}",
        format_featstruct(frame.discriminate("is_noun")?.mark())
    );
    println!("\nWord     Tag          is_noun   via_proper   via_common");
    for i in 0..words.len() {
        println!(
            "{:<8} {:<12} {:<9} {:<12} {}",
            words[i],
            tags[i],
            nouns[i],
            show(via_proper[i]),
            show(via_common[i])
        );
    }
    println!("— means this premise supplies no conclusion.");

    // Can the inference be reversed? The common noun witnesses the difference.
    let converse = noun
        .combine(SetOperation::Difference, &proper, "noun_not_proper")?
        .as_model("converse", Plan::from_var("tokens"))?;
    let counterexamples = converse.predict(&tokens)?;
    let mask = Rows::of_base("example", "tokens", &counterexamples).bool("noun_not_proper")?;
    assert_eq!(mask, [false, false, false, true]);
    println!("Noun minus ProperNoun  {mask:?}");
    Ok(())
}
