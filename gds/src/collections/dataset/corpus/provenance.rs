//! The GQL projection of Corpus evidence and Layer Forms.

use std::collections::{BTreeMap, BTreeSet};

use crate::collections::dataset::base_frame::graph_source::{GraphSources, LinkSource, NodeSource};
use crate::collections::dataset::core::frame::FrameError;
use crate::collections::dataset::core::table::{Rows, Table};

use super::{Corpus, LayerForm, ValueReading, DOCUMENT_COL_FILEID};

/// One occurrence in the read-only Corpus projection.
struct ProvenanceNode {
    id: String,
    label: &'static str,
    text: BTreeMap<&'static str, String>,
    numbers: BTreeMap<&'static str, u64>,
}

impl ProvenanceNode {
    fn new(id: String, label: &'static str) -> Self {
        Self {
            id,
            label,
            text: BTreeMap::new(),
            numbers: BTreeMap::new(),
        }
    }
}

impl Corpus {
    /// Project Corpus evidence for MATCH. Layer Forms are already reconstructed by the driver.
    pub(super) fn provenance_sources(
        &self,
        layer_forms: &[LayerForm],
        include_forms: bool,
    ) -> Result<GraphSources, FrameError> {
        let c = "corpus";
        let refused = |ground| FrameError::refused(c, ground);
        let mut nodes = vec![ProvenanceNode::new("corpus".into(), "Corpus")];
        let mut links = Vec::<(String, &'static str, String)>::new();
        let spec = self.spec();
        nodes[0].text.extend([
            ("name", spec.id.clone()),
            ("subject", spec.subject.clone()),
            ("scope", spec.scope.clone()),
        ]);
        let rows = Rows::of_base(c, "sources", self.sources());
        let hashes = rows.distinct("hash")?;
        let uris = rows.text("uri")?;
        let media = rows.text("media_type")?;
        let lengths = rows.u64("len")?;
        let mut sources = BTreeSet::new();
        for (i, hash) in hashes.iter().enumerate() {
            let id = format!("source:{hash}");
            let mut node = ProvenanceNode::new(id.clone(), "Source");
            node.text.extend([
                ("hash", hash.clone()),
                ("uri", uris[i].clone()),
                ("media_type", media[i].clone()),
            ]);
            node.numbers.insert("len", lengths[i]);
            nodes.push(node);
            sources.insert(hash.clone());
            links.push(("corpus".into(), "HAS_SOURCE", id));
        }
        let rows = Rows::of_base(c, "documents", self.documents());
        let hashes = rows.text("source")?;
        let has_fileid = self.documents().column_names().iter()
            .any(|name| name == DOCUMENT_COL_FILEID);
        let keys = if has_fileid {
            rows.distinct("fileid")?
        } else {
            hashes.clone()
        };
        let mut documents = BTreeMap::<String, Vec<String>>::new();
        for (i, (hash, key)) in hashes.iter().zip(&keys).enumerate() {
            if !sources.contains(hash) {
                return Err(refused(format!(
                    "Document `{key}` names missing Source `{hash}`"
                )));
            }
            let id = format!("document:{i}");
            let mut node = ProvenanceNode::new(id.clone(), "Document");
            node.text.insert("name", key.clone());
            node.text.insert("hash", hash.clone());
            if has_fileid {
                node.text.insert("fileid", key.clone());
            }
            nodes.push(node);
            documents.entry(key.clone()).or_default().push(id.clone());
            links.push(("corpus".into(), "HAS_DOCUMENT", id.clone()));
            links.push((id, "GROUNDED_IN", format!("source:{hash}")));
        }
        let mut layers = BTreeSet::new();
        for form in layer_forms {
            let name = form.layer();
            let id = format!("layer:{name}");
            let mut node = ProvenanceNode::new(id.clone(), "Layer");
            let reading = match form.reading() {
                ValueReading::Whole => "whole",
                ValueReading::After(separator) => {
                    node.text.insert("separator", separator.to_string());
                    "after"
                }
            };
            node.text.extend([
                ("name", name.to_owned()),
                ("licensed", form.licensed().to_owned()),
                ("guideline_version", form.guideline_version().map_err(|error| refused(error.to_string()))?),
                ("reading", reading.to_owned()),
            ]);
            nodes.push(node);
            layers.insert(name.to_owned());
            links.push(("corpus".into(), "HAS_LAYER", id));
        }
        let mut forms = BTreeMap::new();
        // Sort identities are local to a layer, even when two tagsets use the same names.
        let sort_id = |layer: &str, sort: &str| format!("sort:{}:{layer}:{sort}", layer.len());
        if include_forms {
            for form in layer_forms {
                let layer = form.layer();
                let layer_id = format!("layer:{layer}");
                forms.insert(layer, form);
                for sort in form.taxonomy().sorts() {
                    let id = sort_id(layer, sort);
                    let mut node = ProvenanceNode::new(id.clone(), "Sort");
                    node.text.extend([("name", sort.clone()), ("layer", layer.to_owned())]);
                    nodes.push(node);
                    links.push((layer_id.clone(), "HAS_SORT", id));
                }
                links.push((layer_id, "LICENSES_SORT", sort_id(layer, form.licensed())));
                for (child, parent) in form.taxonomy().dag().edges() {
                    links.push((
                        sort_id(layer, &child),
                        "SUBTYPE_OF",
                        sort_id(layer, &parent),
                    ));
                }
            }
        }
        let rows = Rows::of_base(c, "annotations", self.annotations());
        let columns = [
            "document",
            "span_unit",
            "value",
            "layer",
            "annotator",
            "guideline_version",
            "derivation",
        ];
        let texts: BTreeMap<_, _> = columns
            .into_iter()
            .map(|name| Ok((name, rows.text(name)?)))
            .collect::<Result<_, FrameError>>()?;
        let starts = rows.u64("span_start")?;
        let ends = rows.u64("span_end")?;
        for i in 0..starts.len() {
            let key = &texts["document"][i];
            let document = match documents.get(key).map(Vec::as_slice) {
                Some([id]) => id.clone(),
                Some(_) => {
                    return Err(refused(format!(
                        "Annotation {i} has ambiguous legacy Document key `{key}`"
                    )))
                }
                None => {
                    return Err(refused(format!(
                        "Annotation {i} names missing Document `{key}`"
                    )))
                }
            };
            let layer = &texts["layer"][i];
            let layer_id = format!("layer:{layer}");
            if layers.insert(layer.clone()) {
                // An annotation may name a layer without a declared Form. Do not
                // manufacture a taxonomy or claim its value has been licensed.
                let mut node = ProvenanceNode::new(layer_id.clone(), "Layer");
                node.text.insert("name", layer.clone());
                nodes.push(node);
                links.push(("corpus".into(), "HAS_LAYER", layer_id.clone()));
            }
            let id = format!("annotation:{i}");
            let mut node = ProvenanceNode::new(id.clone(), "Annotation");
            for column in columns {
                node.text.insert(column, texts[column][i].clone());
            }
            if let Some(form) = forms.get(layer.as_str()) {
                let sort = form.read_sort(&texts["value"][i]);
                node.text.insert("read_sort", sort.to_owned());
                if form.taxonomy().contains(sort) {
                    links.push((id.clone(), "READS_AS", sort_id(layer, sort)));
                }
            }
            node.numbers
                .extend([("span_start", starts[i]), ("span_end", ends[i])]);
            nodes.push(node);
            links.push((document, "HAS_ANNOTATION", id.clone()));
            links.push((id, "IN_LAYER", layer_id));
        }
        let mut table = Table::new(c)
            .text("id", nodes.iter().map(|n| n.id.clone()))
            .text("label", nodes.iter().map(|n| n.label));
        let properties = [
            "name",
            "subject",
            "scope",
            "fileid",
            "hash",
            "uri",
            "media_type",
            "document",
            "span_unit",
            "value",
            "layer",
            "annotator",
            "guideline_version",
            "derivation",
            "licensed",
            "reading",
            "separator",
        ];
        for property in properties
            .into_iter()
            .chain(include_forms.then_some("read_sort"))
        {
            table = table.opt_text(
                property,
                nodes
                    .iter()
                    .map(|n| n.text.get(property).cloned())
                    .collect(),
            );
        }
        for property in ["len", "span_start", "span_end"] {
            table = table.opt_u64(
                property,
                nodes
                    .iter()
                    .map(|n| n.numbers.get(property).copied())
                    .collect(),
            );
        }
        let nodes = table.build_base()?;
        let links = Table::new(c)
            .text("id", (0..links.len()).map(|i| format!("link:{i}")))
            .text("source", links.iter().map(|l| l.0.clone()))
            .text("kind", links.iter().map(|l| l.1))
            .text("target", links.iter().map(|l| l.2.clone()))
            .build_base()?;
        Ok(GraphSources::new(
            NodeSource::from_lazy(nodes.scan_appearance())?,
            LinkSource::from_lazy(links.scan_appearance())?,
        ))
    }
}
