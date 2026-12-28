//! Return an admitted Language judgment to the next Model's Form.
//! A verified Boolean column licenses a flag. Its truth still varies by Document.

use super::LogicFrameError::{self, FeatureBridge};
use crate::collections::dataset::{
    corpus::{Corpus, DOCUMENT_COL_FILEID},
    feature::{FeatStruct, FeatValue},
    language::CorpusSelection,
    logic::Logic,
    model::{FormBuilder, Meaning, MeaningSchema},
    node::component::Node,
};

/// Both live and reopened stages supply their admitted row FeatStructs.
/// The Module's witness set, answers and source must all match this appearance.
pub(crate) fn form_from_module<'a>(
    id: &str,
    logic: &Logic,
    corpus: &Corpus,
    node: &Node,
    model: &str,
    form: Option<&MeaningSchema>,
    row_mark: impl FnOnce(&str) -> Option<&'a FeatStruct>,
) -> Result<MeaningSchema, LogicFrameError> {
    let fail = |why: &str| FeatureBridge(format!("module `{id}`: {why}"));
    let module = logic.module(id).ok_or_else(|| fail("not admitted"))?;
    let judgment = module
        .feature_judgment()
        .ok_or_else(|| fail("no Feature judgment"))?;
    if judgment.model != model
        || judgment.stage_end != node.fingerprint()
        || judgment.inference.is_some()
    {
        return Err(fail(
            "expected a direct judgment of the current Model and stage",
        ));
    }
    let name = judgment.feature.as_str();
    let form = form.ok_or_else(|| fail("the Model has no Form"))?;
    let mark = row_mark(name).ok_or_else(|| fail("missing admitted row FeatStruct"))?;
    if !form.admits(mark) {
        return Err(fail("the Form does not license the FeatStruct"));
    }
    let selection = CorpusSelection::of(corpus)?;
    if selection.documents().is_empty()
        || module.provenance().selection != selection
        || !selection.documents().keys().eq(judgment.values.keys())
    {
        return Err(fail("expected the complete nonempty Corpus"));
    }
    let column = node
        .keyed_column(DOCUMENT_COL_FILEID, name)
        .map_err(FeatureBridge)?;
    if judgment.data_type != "bool"
        || column.data_type != "bool"
        || !module
            .provides()
            .iter()
            .any(|p| p.attribute == name && p.sort == "bool")
    {
        return Err(fail("expected a Boolean Feature and matching output port"));
    }
    if column.values != judgment.values {
        return Err(fail(
            "the judgment differs from the realized Feature column",
        ));
    }

    // Only a single, concrete attribute test has a defined reading here.
    // A false row is evidence too. Never discard missing or disagreeing rows.
    let FeatStruct::Dict(dict) = mark else {
        return Err(fail("expected a record FeatStruct"));
    };
    let mut entries = dict.iter();
    let (Some((attribute, value)), None) = (entries.next(), entries.next()) else {
        return Err(fail("expected one attribute test"));
    };
    if attribute == name {
        return Err(fail("a Feature cannot witness its own test"));
    }
    let inputs = node
        .keyed_column(DOCUMENT_COL_FILEID, attribute)
        .map_err(FeatureBridge)?;
    let matches = match (
        form.entries().get(attribute),
        value,
        inputs.data_type.as_str(),
    ) {
        (Some(Meaning::Sort(_)), FeatValue::Text(sort), "str") => form
            .taxonomy()
            .ok_or_else(|| fail("missing taxonomy"))?
            .cases(sort),
        (Some(Meaning::Atoms(_)), FeatValue::Text(atom), "str") => [atom.clone()].into(),
        (Some(Meaning::Flag), FeatValue::Bool(flag), "bool") => [flag.to_string()].into(),
        (Some(Meaning::Number), FeatValue::Number(n), "i64" | "i32" | "u32") => {
            [n.to_string()].into()
        }
        _ => {
            return Err(fail(
                "expected a concrete scalar test matching its input column",
            ))
        }
    };
    for (doc, answer) in &judgment.values {
        let input = inputs
            .values
            .get(doc)
            .and_then(Option::as_ref)
            .ok_or_else(|| fail(&format!("missing `{attribute}` for Document `{doc}`")))?;
        let expected = if matches.contains(input) {
            "true"
        } else {
            "false"
        };
        if answer.as_deref() != Some(expected) {
            return Err(fail(&format!(
                "Feature `{name}` disagrees with its FeatStruct on Document `{doc}`"
            )));
        }
    }
    if form
        .entries()
        .get(name)
        .is_some_and(|meaning| meaning != &Meaning::Flag)
    {
        return Err(fail(&format!("incompatible existing meaning for `{name}`")));
    }
    let mut builder = FormBuilder::revising(form.clone());
    builder
        .license_flag(name)
        .map_err(|e| fail(&e.to_string()))?;
    builder.build().map_err(|e| fail(&e.to_string()))
}
