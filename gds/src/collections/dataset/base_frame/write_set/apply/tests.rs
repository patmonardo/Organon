use super::*;
use crate::collections::dataset::base_frame::statement::Statement;
use crate::collections::dataset::dsl::functions::graph::{matching, node, outgoing};
use crate::{gql_return, tbl_def};
use serde_json::json;
use std::sync::{Arc, Mutex};

fn apply(graph: &mut KnowledgeGraph, changes: Vec<Value>) -> WriteResult {
    let mut writes = WriteSet::default();
    for change in changes {
        writes.add(change).unwrap();
    }
    writes.apply_to(graph).unwrap()
}

fn populated() -> (KnowledgeGraph, WriteResult) {
    let mut graph = KnowledgeGraph::empty().unwrap();
    let result = apply(
        &mut graph,
        vec![
            json!({"op":"createNode", "ref":"$1", "labels":["Model","Executable"], "properties":{"name":"tagger", "rank":1}}),
            json!({"op":"createNode", "ref":"$2", "labels":["Feature"], "properties":{"name":"pos", "rank":2}}),
            json!({"op":"createRelationship", "ref":"$3", "type":"USES", "start":"$1", "end":"$2", "properties":{"note":"initial"}}),
        ],
    );
    (graph, result)
}

fn id(result: &WriteResult, reference: &str) -> String {
    result.ids[reference].as_str().unwrap().into()
}

#[test]
fn creates_frame_graph_and_queries_it_with_the_existing_gql_runner() {
    let (graph, result) = populated();
    let model = id(&result, "$1");
    let feature = id(&result, "$2");
    let link = id(&result, "$3");
    assert_eq!(graph.nodes().row_count(), 2);
    assert_eq!(graph.links().row_count(), 1);
    let entry = graph.link(&link).unwrap().unwrap();
    assert_eq!(
        (entry.source(), entry.target()),
        (model.as_str(), feature.as_str())
    );
    assert_eq!(graph.link_component().outgoing(&model).count(), 1);
    assert_eq!(graph.link_component().incoming(&feature).count(), 1);
    let query = matching(
        node("a").with_label("Executable"),
        [outgoing("r", node("b").with_label("Feature")).with_type("USES")],
    );
    let query = gql_return!(query; a.name as model, r.note as note, b.name as feature);
    let base = Statement::new(query, graph.sources())
        .run_base(None, None)
        .unwrap();
    assert_eq!(base.row_count(), 1);
    assert_eq!(
        base.node().property("model").unwrap().str().unwrap().get(0),
        Some("tagger")
    );
    assert_eq!(
        base.node()
            .property("feature")
            .unwrap()
            .str()
            .unwrap()
            .get(0),
        Some("pos")
    );
    assert_eq!(result.stats["nodesCreated"], 2.0);
    assert_eq!(result.stats["relationshipsCreated"], 1.0);
}

#[test]
fn updates_and_replaces_properties_while_retaining_old_snapshot() {
    let (mut graph, created) = populated();
    let previous = graph.clone();
    let model = id(&created, "$1");
    let link = id(&created, "$3");
    apply(
        &mut graph,
        vec![
            json!({"op":"setProperties", "label":"Model", "target":model, "properties":{"name":"revised", "rank":3, "active":true}}),
            json!({"op":"setProperties", "type":"USES", "target":link, "properties":{"note":null, "weight":0.5}}),
        ],
    );
    assert_eq!(
        graph
            .nodes()
            .get_column("name")
            .unwrap()
            .str()
            .unwrap()
            .get(0),
        Some("revised")
    );
    assert_eq!(
        previous
            .nodes()
            .get_column("name")
            .unwrap()
            .str()
            .unwrap()
            .get(0),
        Some("tagger")
    );
    assert_eq!(graph.links().get_column("note").unwrap().null_count(), 1);
    assert_eq!(
        graph
            .links()
            .get_column("weight")
            .unwrap()
            .f64()
            .unwrap()
            .get(0),
        Some(0.5)
    );
    assert_eq!(
        graph.nodes().get_column("rank").unwrap().dtype(),
        &DataType::Int64
    );
    apply(
        &mut graph,
        vec![
            json!({"op":"replaceProperties", "label":"Model", "target":model, "properties":{"description":"new"}}),
        ],
    );
    assert!(graph
        .nodes()
        .get_column("name")
        .unwrap()
        .get(0)
        .unwrap()
        .is_null());
    assert!(graph
        .nodes()
        .get_column("rank")
        .unwrap()
        .get(0)
        .unwrap()
        .is_null());
    assert_eq!(
        graph
            .nodes()
            .get_column("name")
            .unwrap()
            .str()
            .unwrap()
            .get(1),
        Some("pos")
    );
    assert!(graph.node(&model).unwrap().is_some());
}

#[test]
fn failed_batch_preserves_frames_indexes_pending_changes_and_callbacks() {
    let (mut graph, created) = populated();
    let model = id(&created, "$1");
    let fingerprint = (graph.nodes().fingerprint(), graph.links().fingerprint());
    let calls = Arc::new(Mutex::new(Vec::new()));
    let callback = calls.clone();
    let mut writes = WriteSet::default();
    let fresh = writes.new_ref();
    writes.bind(&fresh, move |value| callback.lock().unwrap().push(value));
    writes.add(json!({"op":"createNode", "ref":fresh, "labels":["New"], "properties":{"name":"unpublished"}})).unwrap();
    writes.add(json!({"op":"setProperties", "target":model, "label":"Model", "properties":{"name":"unpublished"}})).unwrap();
    writes
        .add(json!({"op":"deleteNode", "target":model}))
        .unwrap();
    assert!(writes.apply_to(&mut graph).is_err());
    assert_eq!(
        (graph.nodes().fingerprint(), graph.links().fingerprint()),
        fingerprint
    );
    assert_eq!(graph.link_component().outgoing(&model).count(), 1);
    assert_eq!(writes.pending(), 3);
    assert!(writes.ids().is_empty());
    assert!(writes.stats().is_empty());
    assert!(!writes.sent && !writes.committed);
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn detach_delete_rebuilds_surviving_node_and_endpoint_indexes() {
    let (mut graph, created) = populated();
    let model = id(&created, "$1");
    let feature = id(&created, "$2");
    let link = id(&created, "$3");
    let result = apply(
        &mut graph,
        vec![
            json!({"op":"deleteNode", "target":model, "detach":true}),
            json!({"op":"deleteNode", "target":model, "detach":true}),
        ],
    );
    assert_eq!(result.stats["nodesDeleted"], 1.0);
    assert_eq!(result.stats["relationshipsDeleted"], 1.0);
    assert!(graph.node(&model).unwrap().is_none());
    assert!(graph.link(&link).unwrap().is_none());
    assert_eq!(graph.node(&feature).unwrap().unwrap().row(), 0);
    assert_eq!(graph.link_component().incoming(&feature).count(), 0);
    assert_eq!(graph.link_component().outgoing(&model).count(), 0);
}

#[test]
fn merges_reuse_identities_and_report_updates() {
    let (mut graph, created) = populated();
    let model = id(&created, "$1");
    let feature = id(&created, "$2");
    let link = id(&created, "$3");
    let result = apply(
        &mut graph,
        vec![
            json!({"op":"mergeNode", "ref":"$m", "label":"Model", "key":{"name":"tagger"}, "onMatch":{"rank":4}}),
            json!({"op":"mergeRelationship", "ref":"$r", "type":"USES", "start":"$m", "end":feature, "key":{}, "onMatch":{"note":"merged"}}),
            json!({"op":"mergeNode", "ref":"$n", "label":"Corpus", "key":{"name":"texts"}, "onCreate":{"rank":5}}),
        ],
    );
    assert_eq!(id(&result, "$m"), model);
    assert_eq!(id(&result, "$r"), link);
    assert_eq!(graph.nodes().row_count(), 3);
    assert_eq!(graph.links().row_count(), 1);
    assert_eq!(
        graph
            .nodes()
            .get_column("rank")
            .unwrap()
            .i64()
            .unwrap()
            .get(0),
        Some(4)
    );
    assert_eq!(
        graph
            .links()
            .get_column("note")
            .unwrap()
            .str()
            .unwrap()
            .get(0),
        Some("merged")
    );
}

#[test]
fn labels_can_expand_from_scalar_to_list_and_are_queryable() {
    let nodes = tbl_def!((id:["a", "b"]), (label:["Model", "Feature"])).unwrap();
    let empty = KnowledgeGraph::empty().unwrap();
    let mut graph = KnowledgeGraph::new(nodes, empty.links().clone()).unwrap();
    let result = apply(
        &mut graph,
        vec![
            json!({"op":"addLabels", "target":"a", "labels":["Executable", "Executable"]}),
            json!({"op":"removeLabels", "target":"a", "labels":["Model"]}),
        ],
    );
    assert_eq!(result.stats["labelsAdded"], 1.0);
    assert_eq!(result.stats["labelsRemoved"], 1.0);
    let query = gql_return!(matching(node("n").with_label("Executable"), []); n.id as id);
    let result = Statement::new(query, graph.sources())
        .run(None, None)
        .unwrap();
    assert_eq!(
        result.get_column("id").unwrap().str().unwrap().get(0),
        Some("a")
    );
    let query = gql_return!(matching(node("n").with_label("Feature"), []); n.id as id);
    assert_eq!(
        Statement::new(query, graph.sources())
            .run(None, None)
            .unwrap()
            .row_count(),
        1
    );
}

#[test]
fn invalid_changes_do_not_publish_even_after_an_earlier_successful_operation() {
    let (mut graph, created) = populated();
    let model = id(&created, "$1");
    let fingerprint = (graph.nodes().fingerprint(), graph.links().fingerprint());
    for invalid in [
        json!({"op":"createRelationship", "ref":"$r", "type":"USES", "start":model, "end":"missing"}),
        json!({"op":"setProperties", "target":model, "properties":{"rank":1.5}}),
        json!({"op":"setProperties", "target":model, "properties":{"name":123}}),
        json!({"op":"setProperties", "target":model, "properties":{"nested":{"x":1}}}),
        json!({"op":"setProperties", "target":model, "properties":{"id":"changed"}}),
        json!({"op":"setProperties", "target":model, "graphName":"other", "properties":{}}),
        json!({"op":"unsupported"}),
    ] {
        let mut writes = WriteSet::default();
        writes.add(json!({"op":"setProperties", "target":model, "properties":{"name":"should rollback"}})).unwrap();
        writes.add(invalid).unwrap();
        assert!(writes.apply_to(&mut graph).is_err());
        assert_eq!(
            (graph.nodes().fingerprint(), graph.links().fingerprint()),
            fingerprint
        );
        assert_eq!(writes.pending(), 2);
    }
}

#[test]
fn success_rebinds_once_and_rejects_reapplying_a_completed_or_drained_set() {
    let mut graph = KnowledgeGraph::empty().unwrap();
    let mut writes = WriteSet::default();
    let reference = writes.new_ref();
    let calls = Arc::new(Mutex::new(Vec::new()));
    let captured = calls.clone();
    writes.bind(&reference, move |id| captured.lock().unwrap().push(id));
    writes
        .add(json!({"op":"createNode", "ref":reference, "labels":["Model"], "properties":{}}))
        .unwrap();
    let result = writes.apply_to(&mut graph).unwrap();
    assert_eq!(*calls.lock().unwrap(), vec![result.ids[&reference].clone()]);
    assert_eq!(writes.pending(), 0);
    assert!(writes.sent && writes.committed);
    assert!(writes.apply_to(&mut graph).is_err());
    assert_eq!(graph.nodes().row_count(), 1);
    let mut drained = WriteSet::default();
    drained
        .add(json!({"op":"deleteNode", "target":result.ids[&reference]}))
        .unwrap();
    drained.take_pending();
    assert!(drained.apply_to(&mut graph).is_err());
    assert_eq!(graph.nodes().row_count(), 1);
}
