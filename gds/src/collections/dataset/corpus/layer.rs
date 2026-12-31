//! Public layer API shared by Corpus formation, valuation and reflection.

pub use super::concept::*;
pub use super::judgment::LayerValuation;

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use std::collections::BTreeSet;
    use crate::collections::dataset::{
        base_frame::BaseFrame, core::taxonomy::{Compatibility, Taxonomy},
        feature::role::Provenance, model::MeaningSchema,
    };
    use crate::collections::dataset::corpus::Corpus;
    use crate::collections::dataset::model::Inappropriate;
    use crate::collections::dataset::core::table::Rows;
    use crate::collections::dataset::language::tagger::LookupTagger;
    use crate::collections::dataset::language::tokenizer::WhitespaceTokenizer;

    fn s(text: &str) -> String {
        text.to_string()
    }

    /// A small tagset: nouns and verbs under `word`, determiners beside them.
    fn tagset() -> Taxonomy {
        Taxonomy::from_edges(
            [
                ("N", "word"),
                ("V", "word"),
                ("DET", "word"),
                ("NN", "N"),
                ("NNS", "N"),
                ("VB", "V"),
                ("VBZ", "V"),
                ("DT", "DET"),
            ]
            .map(|(a, b)| (s(a), s(b))),
        )
        .expect("bounded complete")
    }

    fn form() -> LayerForm {
        LayerForm::new("pos", tagset(), "word")
            .expect("form")
            .with_reading(ValueReading::After('/'))
    }

    /// Two documents tagged by a lookup tagger that does not know `purrs`.
    fn tagged(form: &LayerForm) -> Corpus {
        let mut corpus = Corpus::from_texts(&["the dog barks", "a cat purrs"]).expect("corpus");
        let tagger = LookupTagger::new(HashMap::from([
            (s("the"), s("DT")),
            (s("a"), s("DT")),
            (s("dog"), s("NN")),
            (s("cat"), s("NN")),
            (s("barks"), s("VBZ")),
        ]));
        corpus
            .annotate_tags(
                &WhitespaceTokenizer,
                &tagger,
                &form.provenance("lookup", "dictionary").expect("provenance"),
            )
            .expect("annotated");
        corpus
    }

    fn column(frame: &BaseFrame, name: &str) -> Vec<String> {
        Rows::of_base("corpus", "layer valuation", frame).text(name).unwrap()
    }

    #[test]
    fn a_rule_can_license_more_than_its_grounds_witness() {
        use crate::collections::dataset::corpus::{CorpusFrames, LayerRefusal};

        let nouns = LayerForm::new("pos", tagset(), "N")
            .unwrap()
            .with_reading(ValueReading::After('/'));
        let frames = CorpusFrames::new(tagged(&nouns), vec![nouns]);
        let rules = frames.rules().unwrap();
        let pos = rules.layer("pos").unwrap();
        assert_eq!(pos.implications().collect::<Vec<_>>(), [("NN", "N"), ("NNS", "N")]);
        assert_eq!(pos.judge("dogs/NNS"), Ok("NNS"));
        assert_eq!(pos.judge("the/DT"), Err(LayerRefusal::OutsideLicense {
            sort: "DT", licensed: "N",
        }));
        assert_eq!(pos.judge("purrs/UNK"), Err(LayerRefusal::UnknownSort { sort: "UNK" }));

        let grounds = frames.grounds().unwrap();
        let judged = grounds.layer("pos").unwrap();
        assert_eq!(judged.form(), pos.form());
        assert_eq!(judged.refused().row_count(), 4);
        assert!(judged.stale_guidelines().is_empty());
        let witnesses = judged.witnesses("N").unwrap();
        assert_eq!(column(&witnesses, "raw_value"), ["dog/NN", "cat/NN"]);
        assert_eq!(column(&witnesses, "derivation"), ["dictionary", "dictionary"]);
        assert_eq!(judged.witnesses("NNS").unwrap().row_count(), 0);
        assert!(judged.witnesses("word").is_err());
        assert!(!judged.reflection().contains("NNS"));
    }

    #[test]
    fn a_rule_without_observations_differs_from_observations_without_a_rule() {
        use crate::collections::dataset::corpus::CorpusFrames;

        let other = LayerForm::new("other", tagset(), "word").unwrap();
        let mut frames = CorpusFrames::new(tagged(&form()), vec![other.clone()]);
        let grounds = frames.grounds().unwrap();
        assert_eq!(grounds.undeclared(), &BTreeSet::from([s("pos")]));
        assert!(grounds.layer("pos").is_none());
        assert!(grounds.layer("other").unwrap().reflection().is_empty());

        frames.layers.push(form());
        let complete = frames.grounds().unwrap();
        assert_eq!(complete.layers().collect::<Vec<_>>(), ["other", "pos"]);
        assert!(complete.undeclared().is_empty());
        frames.layers.push(other);
        assert!(matches!(frames.grounds(), Err(LayerError::DuplicateLayer(name)) if name == "other"));
    }

    #[test]
    fn a_layer_form_taken_from_the_models_form_is_the_form_written_by_hand() {
        let by_hand = LayerForm::new("pos", tagset(), "word").unwrap();
        let model_form = MeaningSchema::new()
            .with_taxonomy(tagset())
            .sort("pos", "word");
        let from_model = LayerForm::from_form(&model_form, "pos").unwrap();
        assert_eq!(from_model, by_hand);
        assert_eq!(
            from_model.guideline_version().unwrap(),
            by_hand.guideline_version().unwrap()
        );
    }

    #[test]
    fn a_layer_the_models_form_does_not_license_gets_no_form() {
        let flat = MeaningSchema::new().sort("pos", "word");
        assert!(matches!(LayerForm::from_form(&flat, "pos"), Err(LayerError::NoTagset)));
        let unlicensed = MeaningSchema::new().with_taxonomy(tagset()).number("pos");
        assert!(matches!(
            LayerForm::from_form(&unlicensed, "pos"),
            Err(LayerError::NotLicensed(_))
        ));
        assert!(matches!(
            LayerForm::from_form(&unlicensed, "ner"),
            Err(LayerError::NotLicensed(_))
        ));
    }

    #[test]
    fn a_layer_is_read_as_the_valuation_of_its_form() {
        let form = form();
        use crate::collections::dataset::{Grounded, Judgment};
        let valuation = Corpus::judge(&tagged(&form), &form).expect("valuation");
        assert_eq!(valuation.scope(), &form);
        let ground = valuation.ground();

        // Five tokens are in the tagset. `purrs` came back `UNK`, which the tagset does not have.
        assert_eq!(ground.accepted.row_count(), 5);
        assert_eq!(ground.refused.row_count(), 1);
        assert_eq!(column(valuation.refused(), "value"), ["UNK"]);
        assert_eq!(
            column(valuation.refused(), "ground"),
            ["`UNK` is not a sort of the tagset"]
        );
        assert_eq!(column(valuation.refused(), "document"), ["doc/1"]);
        // The Form's own verdict is the Model's.
        assert_eq!(
            valuation.violations(),
            [Inappropriate::OutsideMeaning {
                path: "value".into(),
                value: "UNK".into()
            }]
        );
        assert!(!valuation.is_clean());
        use crate::collections::dataset::Syllogism;
        let nouns = Corpus::infer(valuation, "N").unwrap();
        assert!(*nouns.conclusion());
        assert_eq!(nouns.premise().ground().refused.row_count(), 1);
        let plural = Corpus::infer(nouns.into_parts().0, "NNS").unwrap();
        assert!(!plural.conclusion());
        assert!(Corpus::infer(plural.into_parts().0, "UNK").is_err());
    }

    #[test]
    fn counts_roll_up_the_hierarchy_once_each() {
        let form = form();
        let valuation = tagged(&form).layer_valuation(&form).unwrap();

        let counts = valuation.counts().unwrap();
        assert_eq!(column(&counts, "sort"), ["DT", "NN", "VBZ"]);

        let rolled = valuation.rolled_up().unwrap();
        let ancestors = column(&rolled, "ancestor");
        let totals: Vec<u32> = rolled
            .dataframe()
            .get_column("n")
            .unwrap()
            .u32()
            .unwrap()
            .iter()
            .map(|n| n.unwrap())
            .collect();
        let at = |sort: &str| totals[ancestors.iter().position(|a| a == sort).unwrap()];
        // 2 DT, 2 NN, 1 VBZ: and every level above, up to the licensed `word`.
        assert_eq!(
            (at("DT"), at("DET"), at("NN"), at("N"), at("VBZ"), at("V")),
            (2, 2, 2, 2, 1, 1)
        );
        assert_eq!(at("word"), 5);
        // Nothing above the licensed sort.
        assert!(!ancestors.contains(&s("bot")));
    }

    #[test]
    fn the_reflection_is_what_the_data_supports_at_every_level() {
        let form = form();
        let valuation = tagged(&form).layer_valuation(&form).unwrap();

        assert_eq!(
            valuation.reflection(),
            ["DET", "DT", "N", "NN", "V", "VBZ", "word"]
                .map(s)
                .into_iter()
                .collect()
        );
    }

    #[test]
    fn a_layer_may_license_only_part_of_the_tagset() {
        // This layer only licenses nouns: verbs and determiners are refused, as sorts the
        // tagset has but this layer does not.
        let nouns = LayerForm::new("pos", tagset(), "N")
            .unwrap()
            .with_reading(ValueReading::After('/'));
        let corpus = tagged(&form());

        let valuation = corpus.layer_valuation(&nouns).unwrap();

        assert_eq!(valuation.accepted().row_count(), 2);
        assert_eq!(valuation.refused().row_count(), 4);
        assert!(column(valuation.refused(), "ground")
            .contains(&s("`DT` is a sort of the tagset but not at or below `N`")));
        // Its rolled-up counts stop at the licensed sort.
        let ancestors = column(&valuation.rolled_up().unwrap(), "ancestor");
        assert_eq!(ancestors, ["N", "NN"]);
    }

    #[test]
    fn the_guideline_is_the_form_so_another_tagset_makes_a_layer_stale() {
        let form = form();
        let pinned = form.guideline_version().unwrap();
        assert!(pinned.starts_with("pos@"));

        // A wider tagset is a different guideline version.
        let wider = LayerForm::new(
            "pos",
            Taxonomy::from_edges(
                tagset()
                    .dag()
                    .edges()
                    .into_iter()
                    .chain([(s("JJ"), s("word"))]),
            )
            .unwrap(),
            "word",
        )
        .unwrap();
        assert_ne!(wider.guideline_version().unwrap(), pinned);

        // A layer annotated under the old tagset is stale to the wider Form, and clean to its own
        // once the unknown tag is refused: staleness is about which guideline, not which values.
        let mut corpus = tagged(&form);
        let valuation_old = corpus.layer_valuation(&form).unwrap();
        assert!(valuation_old.stale_guidelines().is_empty());
        let valuation_wide = corpus.layer_valuation(&wider).unwrap();
        assert_eq!(
            valuation_wide.stale_guidelines(),
            &BTreeSet::from([pinned.clone()])
        );

        // An annotator who never pinned a guideline is stale too.
        corpus
            .annotate_tags(
                &WhitespaceTokenizer,
                &LookupTagger::new(HashMap::new()).with_default("NN"),
                &Provenance::new("pos", "bob", "tagset-v0", "manual"),
            )
            .unwrap();
        let valuation = corpus.layer_valuation(&form).unwrap();
        assert_eq!(
            valuation.stale_guidelines(),
            &BTreeSet::from([s("tagset-v0")])
        );
    }

    #[test]
    fn a_form_may_not_license_a_sort_its_tagset_lacks() {
        assert!(matches!(
            LayerForm::new("pos", tagset(), "ADJ"),
            Err(LayerError::UnknownSort(sort)) if sort == "ADJ"
        ));
    }

    #[test]
    fn other_layers_are_not_read() {
        let form = form();
        let mut corpus = tagged(&form);
        corpus
            .annotate_tokens(
                &WhitespaceTokenizer,
                &Provenance::new("tokens", "ws", "v1", "split"),
            )
            .unwrap();

        // The token layer's values (`word:the`) are not in the tag layer's valuation.
        let valuation = corpus.layer_valuation(&form).unwrap();
        assert_eq!(
            valuation.accepted().row_count() + valuation.refused().row_count(),
            6
        );
    }

    // ---- extending a layer's Form -----------------------------------------------------

    /// Every token tagged, so nothing is refused.
    fn fully_tagged(form: &LayerForm) -> Corpus {
        let mut corpus = Corpus::from_texts(&["the dog barks", "a cat purrs"]).expect("corpus");
        let tagger = LookupTagger::new(HashMap::from([
            (s("the"), s("DT")),
            (s("a"), s("DT")),
            (s("dog"), s("NN")),
            (s("cat"), s("NN")),
            (s("barks"), s("VBZ")),
            (s("purrs"), s("VBZ")),
        ]));
        corpus
            .annotate_tags(
                &WhitespaceTokenizer,
                &tagger,
                &form.provenance("lookup", "dictionary").unwrap(),
            )
            .unwrap();
        corpus
    }

    #[test]
    fn a_conservative_extension_leaves_old_annotations_stale_but_conformant() {
        let old = form();
        let corpus = fully_tagged(&old);

        // The proposal: JJ joins the tagset beneath `word`.
        let (newer, diff) = old.extended_with([(s("JJ"), s("word"))]).expect("proposal");

        assert_eq!(diff.compatibility(), Compatibility::Conservative);
        assert_eq!(
            newer.compatibility_with(&old).unwrap(),
            Compatibility::Conservative
        );
        // A new guideline version, so the old annotations are stale to it ...
        assert_ne!(
            newer.guideline_version().unwrap(),
            old.guideline_version().unwrap()
        );
        let valuation = corpus.layer_valuation(&newer).unwrap();
        assert_eq!(valuation.stale_guidelines().len(), 1);
        // ... but nothing is refused and nothing means anything else: conformant.
        assert!(valuation.refused().row_count() == 0);
        assert!(valuation.stale_but_conformant(&old).unwrap());
        // `old` itself is unchanged by the proposal.
        assert!(!old.taxonomy().contains("JJ"));
    }

    #[test]
    fn a_breaking_extension_is_not_conformant_even_when_nothing_is_refused() {
        let old = form();
        let corpus = fully_tagged(&old);
        // Move NN under V: it is no longer a noun. Every old annotation is still *accepted* (it
        // is still a word), but `NN` now means something else, and the Form says so.
        let moved = Taxonomy::from_edges(
            [
                ("N", "word"),
                ("V", "word"),
                ("DET", "word"),
                ("NN", "V"),
                ("NNS", "N"),
                ("VB", "V"),
                ("VBZ", "V"),
                ("DT", "DET"),
            ]
            .map(|(a, b)| (s(a), s(b))),
        )
        .unwrap();
        let newer = LayerForm::new("pos", moved, "word")
            .unwrap()
            .with_reading(ValueReading::After('/'));

        assert_eq!(
            newer.compatibility_with(&old).unwrap(),
            Compatibility::Breaking
        );
        let valuation = corpus.layer_valuation(&newer).unwrap();
        assert!(valuation.refused().row_count() == 0);
        assert!(!valuation.stale_but_conformant(&old).unwrap());
    }

    #[test]
    fn narrowing_what_a_layer_licenses_is_breaking_and_widening_is_not() {
        let word = form();
        let nouns = LayerForm::new("pos", tagset(), "N")
            .unwrap()
            .with_reading(ValueReading::After('/'));

        assert_eq!(
            nouns.compatibility_with(&word).unwrap(),
            Compatibility::Breaking
        );
        assert_eq!(
            word.compatibility_with(&nouns).unwrap(),
            Compatibility::Widening
        );
        assert_eq!(
            word.compatibility_with(&word).unwrap(),
            Compatibility::Identical
        );
    }

    #[test]
    fn a_proposal_that_is_not_a_tagset_comes_back_with_its_repair() {
        let error = form()
            .extended_with(
                [("X", "NN"), ("X", "VB"), ("Y", "NN"), ("Y", "VB")].map(|(a, b)| (s(a), s(b))),
            )
            .expect_err("not bounded complete");

        let LayerError::Taxonomy(error) = error else {
            panic!("a taxonomy error")
        };
        assert!(error.repair_edges().is_some(), "{error}");
    }
}
