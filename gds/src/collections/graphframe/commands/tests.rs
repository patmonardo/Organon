use super::configs::SamplingConfig;
use super::GraphFrame;
use crate::projection::RelationshipType;
use crate::types::graph_store::{DatabaseId, GraphStore};
use serde_json::json;

fn sample_frame() -> GraphFrame {
    GraphFrame::from_snapshot(
        "links",
        &DatabaseId::new("main"),
        &json!({
            "nodes":[10,20,30], "nodeProperties":{"rank":[1,2,3]},
            "relationships":[
                {"source":10,"target":20,"type":"A","properties":{"weight":2.5}},
                {"source":20,"target":30,"type":"B"}
            ]
        }),
    )
    .unwrap()
}

#[test]
fn commands_return_independent_frames_before_publication() {
    let source = sample_frame();
    let (next, count) = source.drop_node_properties(&["rank".into()], true).unwrap();
    assert_eq!(count, 1);
    assert!(source.store().has_node_property("rank"));
    assert!(!next.store().has_node_property("rank"));
    assert!(source
        .drop_node_properties(&["rank".into(), "missing".into()], true)
        .is_err());
    let values = source
        .stream_node_properties(&["rank".into()], &[], false)
        .unwrap();
    assert_eq!(
        (values[0].node_id, &values[0].property_value),
        (10, &json!(1))
    );
    let (sample, report) = next
        .sample(
            "links",
            &SamplingConfig {
                sample_node_count: Some(2),
                seed: Some(17),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(sample.node_count().unwrap(), 2);
    assert_eq!(report.origin_node_count, 3);
    assert_eq!(source.node_count().unwrap(), 3);
}

#[test]
fn streams_respect_a_graphframe_selection_and_edits_require_the_whole_graph() {
    let original = sample_frame();
    let a = RelationshipType::of("A");
    let b = RelationshipType::of("B");
    let view = original
        .select_relationship_type(a.clone())
        .collect()
        .unwrap();
    let rows = view.stream_relationships(&[]).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!((rows[0].source_node_id, rows[0].target_node_id), (10, 20));
    assert!(view.stream_relationships(&[b.clone()]).unwrap().is_empty());
    let properties = view
        .stream_relationship_properties(&["weight".into()], &[])
        .unwrap();
    assert_eq!(properties[0].property_value, json!(2.5));
    assert!(view.drop_relationships(&a).is_err());
    let (next, _) = original.drop_relationships(&b).unwrap();
    assert_eq!(next.stream_relationships(&[]).unwrap().len(), 1);
    assert_eq!(original.stream_relationships(&[]).unwrap().len(), 2);
}
