use super::*;
use serde_json::json;
use std::sync::Mutex;

fn route(function: BackendFunction, name: &str, transactions: bool) -> WriteRoute {
    WriteRoute {
        backend: WriteBackend {
            name: "graph_backend".into(),
            function,
            request_index: 0,
            args: vec![Value::Null, json!({"store": "forms"})],
            graph: true,
            graph_name: Some(name.into()),
        },
        transactions,
        graph_name: Some(name.into()),
        endpoints: None,
    }
}

#[test]
fn node_link_changes_keep_order_and_resolve_earlier_flush_ids() {
    let mut writes = WriteSet::default();
    let model = writes.new_ref();
    let feature = writes.new_ref();
    let link = writes.new_ref();
    let model_change = json!({"op": "createNode", "ref": model, "labels": ["Model"], "properties": {"name": "tagger"}});
    writes.add(model_change.clone()).unwrap();
    writes.add(json!({"op": "createNode", "ref": feature, "labels": ["Feature"], "properties": {"name": "pos"}})).unwrap();
    assert_eq!(writes.pending(), 2);
    assert_eq!(writes.take_pending()[0], model_change);
    assert_eq!(writes.pending(), 0);
    assert_eq!(writes.changes().len(), 2);
    assert!(!writes.sent); // The executor must record actual backend success.

    writes.absorb(WriteResponse {
        ids: [(model.clone(), json!(10)), (feature.clone(), json!(11))].into(),
        stats: [("nodesCreated".into(), 2.0)].into(),
    });
    writes.add(json!({"op": "createRelationship", "ref": link, "type": "USES", "start": model, "end": feature, "properties": {}})).unwrap();
    let pending = writes.take_pending();
    assert_eq!(
        pending,
        vec![
            json!({"op": "createRelationship", "ref": "$3", "type": "USES", "start": 10, "end": 11, "properties": {}})
        ]
    );
    // Backend resolution does not rewrite the historical authored changes.
    assert_eq!(writes.changes()[2]["start"], "$1");
    assert_eq!(writes.result().stats["nodesCreated"], 2.0);
    assert!(writes.take_pending().is_empty());
}

#[test]
fn graph_names_share_one_backend_but_different_functions_or_args_are_refused() {
    let function = BackendFunction::default();
    let first = route(function.clone(), "default", true);
    let mut writes = WriteSet::default();
    writes.route(first.clone()).unwrap();
    let mut second = route(function.clone(), "ontology", true);
    // A graph binding's display name does not determine backend identity.
    second.backend.name = "alias".into();
    assert!(same_backend(&first.backend, &second.backend));
    writes.route(second).unwrap();
    assert!(writes.transactional);

    assert!(writes
        .route(route(BackendFunction::default(), "default", false))
        .is_err());
    assert!(writes.transactional); // Failed routing must not modify state.
    let mut changed_args = route(function.clone(), "default", true);
    changed_args.backend.args[1] = json!({"store": "another"});
    assert!(writes.route(changed_args).is_err());
    let mut definition = route(function.clone(), "default", true);
    definition.backend.graph = false;
    assert!(writes.route(definition).is_err());
    writes.route(route(function, "default", false)).unwrap();
    assert!(!writes.transactional);
}

#[test]
fn delete_deduplication_scopes_types_and_canonicalizes_structural_ids() {
    let mut writes = WriteSet::default();
    assert!(writes.mark_deleted("node", &json!(1)));
    assert!(!writes.mark_deleted("node", &json!(1.0)));
    assert!(writes.mark_deleted("node", &json!("1")));
    assert!(writes.mark_deleted("link", &json!(1)));
    assert!(writes.mark_deleted("node", &json!({"left": 1, "right": ["x", true]})));
    assert!(!writes.mark_deleted("node", &json!({"right": ["x", true], "left": 1})));
    assert!(writes.mark_deleted("node", &json!(-0.0)));
    assert!(!writes.mark_deleted("node", &json!(0)));
}

#[test]
fn response_rebinds_once_accumulates_stats_and_preserves_nested_values() {
    let mut writes = WriteSet::default();
    let reference = writes.new_ref();
    let calls = Arc::new(Mutex::new(Vec::new()));
    let captured = calls.clone();
    writes.bind(&reference, move |id| captured.lock().unwrap().push(id));
    writes.absorb(WriteResponse {
        ids: [(reference.clone(), json!(42))].into(),
        stats: [("propertiesSet".into(), 2.0)].into(),
    });
    writes.absorb(WriteResponse {
        ids: [(reference.clone(), json!(42))].into(),
        stats: [("propertiesSet".into(), 3.0)].into(),
    });
    assert_eq!(*calls.lock().unwrap(), vec![json!(42)]);
    assert_eq!(writes.result().stats["propertiesSet"], 5.0);
    let mut result = json!({"nested": ["$1", {"id": "$1"}], "$1": "$literal", "unknown": "$2"});
    let ids = [(reference, json!(42)), ("$2".into(), json!(99))].into();
    replace_refs(&mut result, &ids, &writes.refs());
    assert_eq!(
        result,
        json!({"nested": [42, {"id": 42}], "$1": "$literal", "unknown": "$2"})
    );
}

#[test]
fn request_envelopes_match_the_flowquery_wire_contract() {
    let change = json!({"op": "deleteNode", "target": "n", "detach": true});
    let request = WriteRequest::new(vec![change.clone()]).unwrap();
    assert_eq!(
        serde_json::to_value(&request).unwrap(),
        json!({"version": 1, "operation": "write", "changes": [change]})
    );
    for (operation, text) in [
        (TransactionOperation::Commit, "commit"),
        (TransactionOperation::Rollback, "rollback"),
    ] {
        assert_eq!(
            serde_json::to_value(TransactionRequest::new(operation)).unwrap(),
            json!({"version": 1, "operation": text})
        );
    }
    let mut writes = WriteSet::default();
    for bad in [Value::Null, json!([]), json!({"op": 1}), json!({})] {
        assert!(writes.add(bad.clone()).is_err());
        assert!(WriteRequest::new(vec![bad]).is_err());
    }
    assert_eq!(writes.pending(), 0);
    assert!(writes.changes().is_empty());
}

#[test]
fn backend_arguments_compare_by_value_and_description_omits_request_slot() {
    let function = BackendFunction::default();
    let first = route(function.clone(), "forms", true);
    let mut second = first.clone();
    second.backend.args[1] = json!({"store": "forms"});
    assert!(same_backend(&first.backend, &second.backend));
    assert_eq!(
        first.backend.description(),
        "graph forms (graph_backend({\"store\":\"forms\"}))"
    );
    second.backend.args[1] = json!(1);
    let mut third = second.clone();
    third.backend.args[1] = json!(1.0);
    assert!(same_backend(&second.backend, &third.backend));
    third.backend.args[1] = json!("1");
    assert!(!same_backend(&second.backend, &third.backend));
}
