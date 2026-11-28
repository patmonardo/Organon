//! Kernel graph projection of the Components and Object Frames of a saved Dataset stage.

use super::{GraphFrame, GraphFrameError};
use crate::collections::dataset::{
    base_frame::graph_source::{GraphSources, LinkSource, NodeSource},
    core::{
        folder::{FrameFolder, FrameFolderError},
        frame::{ConceptDriver, FrameError},
        table::Table,
    },
    corpus::CorpusFrames,
    feature::FeatureFrames,
    language::LanguageFrames,
    link::component::Link,
    logic::LogicFrames,
    model::ModelFrames,
    node::component::Node,
    path::component::Path,
    plan::PlanFrames,
};
use crate::types::graph_store::GraphSnapshotIdentity;

impl GraphFrame {
    /// Project one saved stage as a read-only graph of its three Pipeline
    /// Frames, nine Components, and named Object Frames.
    ///
    /// Node properties retain the stage's Begin:End records and Object Frame
    /// names. Containment links preserve which Frame holds each Component and
    /// which Component owns each Object Frame.
    pub fn from_dataset_stage(
        folder: &FrameFolder,
        stage: usize,
        identity: GraphSnapshotIdentity,
    ) -> Result<Self, GraphFrameError> {
        let mut graph = StageGraph::default();
        graph.nodes.push(StageNode {
            id: "stage".into(),
            label: "DatasetStage",
            name: stage.to_string(),
            beginning: None,
            end: None,
        });
        let instances = folder.read_instances(stage)?;
        for (level, name) in [
            ("bf", "BaseFrame"),
            ("mf", "MetaFrame"),
            ("lf", "LogicFrame"),
        ] {
            let instance = instances
                .iter()
                .find(|instance| instance.level == level)
                .ok_or_else(|| {
                    FrameError::refused("dataset-stage", format!("missing {level} instance"))
                })
                .map_err(FrameFolderError::from)?;
            graph.nodes.push(StageNode {
                id: level.into(),
                label: "PipelineFrame",
                name: name.into(),
                beginning: Some(instance.beginning.clone()),
                end: Some(instance.end.clone()),
            });
            graph
                .links
                .push(("stage".into(), "HAS_FRAME", level.into()));
        }
        graph.add_component::<Node>(folder, "bf", stage)?;
        graph.add_component::<Link>(folder, "bf", stage)?;
        graph.add_component::<Path>(folder, "bf", stage)?;
        graph.add_component::<ModelFrames>(folder, "mf", stage)?;
        graph.add_component::<FeatureFrames>(folder, "mf", stage)?;
        graph.add_component::<PlanFrames>(folder, "mf", stage)?;
        graph.add_component::<CorpusFrames>(folder, "lf", stage)?;
        graph.add_component::<LanguageFrames>(folder, "lf", stage)?;
        graph.add_component::<LogicFrames>(folder, "lf", stage)?;

        let sources = graph.into_sources().map_err(FrameFolderError::from)?;
        Self::from_store(sources.collect_graph_store(identity)?.store())
    }
}

#[derive(Default)]
struct StageGraph {
    nodes: Vec<StageNode>,
    links: Vec<(String, &'static str, String)>,
}

struct StageNode {
    id: String,
    label: &'static str,
    name: String,
    beginning: Option<String>,
    end: Option<String>,
}

impl StageGraph {
    fn add_component<D: ConceptDriver>(
        &mut self,
        folder: &FrameFolder,
        level: &str,
        stage: usize,
    ) -> Result<(), FrameFolderError> {
        let frames = folder.concept_frames::<D>(level, stage)?;
        D::from_frames(&frames)?;
        let component_id = format!("{level}/{}", D::CONCEPT);
        self.add_owned(
            level,
            &component_id,
            "Component",
            D::CONCEPT,
            "HAS_COMPONENT",
        );
        for name in frames.names() {
            let id = format!("{component_id}/{name}");
            self.add_owned(&component_id, &id, "ObjectFrame", name, "HAS_OBJECT_FRAME");
        }
        Ok(())
    }

    fn add_owned(
        &mut self,
        owner: &str,
        id: &str,
        label: &'static str,
        name: &str,
        kind: &'static str,
    ) {
        self.nodes.push(StageNode {
            id: id.into(),
            label,
            name: name.into(),
            beginning: None,
            end: None,
        });
        self.links.push((owner.into(), kind, id.into()));
    }

    fn into_sources(self) -> Result<GraphSources, FrameError> {
        let nodes = Table::new("dataset-stage")
            .text("id", self.nodes.iter().map(|node| node.id.as_str()))
            .text("label", self.nodes.iter().map(|node| node.label))
            .text("name", self.nodes.iter().map(|node| node.name.as_str()))
            .opt_text(
                "beginning",
                self.nodes
                    .iter()
                    .map(|node| node.beginning.clone())
                    .collect(),
            )
            .opt_text("end", self.nodes.into_iter().map(|node| node.end).collect())
            .build()?;
        let links = Table::new("dataset-stage")
            .text(
                "id",
                self.links.iter().map(|(_, _, target)| target.as_str()),
            )
            .text(
                "source",
                self.links.iter().map(|(source, _, _)| source.as_str()),
            )
            .text("kind", self.links.iter().map(|(_, kind, _)| *kind))
            .text(
                "target",
                self.links.iter().map(|(_, _, target)| target.as_str()),
            )
            .build()?;
        Ok(GraphSources::new(
            NodeSource::from_lazy(nodes.lazy())?,
            LinkSource::from_lazy(links.lazy())?,
        ))
    }
}
