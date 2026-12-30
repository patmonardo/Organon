//! Two readings of one articulation. The declaration includes optional Object
//! Frames. A stage exposes only those reconstructed by its Component drivers.
//! Structural links describe where to look, independently of Plan admission.

use super::super::{
    folder::{FrameFolder, FrameFolderError},
    idea::{FrameIdea, Triad, OCULUS},
};
use super::{ComponentCell, FrameError};
use crate::collections::dataset::{
    base_frame::kg::KnowledgeGraph,
    core::{frame::Instance, table::Table},
};
use std::collections::{BTreeMap, BTreeSet};

impl Triad<FrameIdea> {
    /// The three Frames, nine Components and 27 local moments, with their
    /// declared tables. No saved Dataset or observations are required.
    pub fn concept_graph(&self) -> Result<KnowledgeGraph, FrameError> {
        let mut graph = Projection::new("oculus", "Oculus", "Oculus");
        for (position, idea, cells) in self.rows() {
            graph.frame(position, idea, None);
            for cell in cells {
                graph.component(&cell, None)?;
            }
        }
        graph.finish()
    }
}

impl FrameFolder {
    /// Read the Components actually present in a stage. An ordinary MetaFrame
    /// stage has no LogicFrame. Use verify() for the separate history checks.
    pub fn concept_graph(&self, stage: usize) -> Result<KnowledgeGraph, FrameFolderError> {
        let instances = self.read_instances(stage)?;
        let mut graph = Projection::new("stage", "DatasetStage", &stage.to_string());
        for (position, idea, cells) in OCULUS.rows() {
            let Some(instance) = instances.iter().find(|i| i.level == idea.level) else {
                if idea.level == "lf" {
                    continue;
                }
                return Err(FrameError::refused(
                    "dataset-stage",
                    format!("missing {} instance", idea.level),
                )
                .into());
            };
            graph.frame(position, idea, Some(instance));
            for cell in cells {
                let saved = cell.read(self, stage)?;
                graph.component(&cell, Some(&saved))?;
            }
        }
        Ok(graph.finish()?)
    }
}

/// An axis changes one position while keeping the other two fixed.
const AXES: [&str; 3] = ["FRAME_AXIS", "COMPONENT_AXIS", "MOMENT_AXIS"];

struct Projection {
    moments: BTreeMap<[&'static str; 3], String>,
    nodes: Vec<Vertex>,
    links: Vec<(String, String, &'static str, String)>,
}

#[derive(Default)]
struct Vertex {
    id: String,
    label: &'static str,
    name: String,
    coordinate: Option<String>,
    component: Option<&'static str>,
    question: Option<&'static str>,
    beginning: Option<String>,
    end: Option<String>,
}

impl Projection {
    fn new(id: &str, label: &'static str, name: &str) -> Self {
        Self {
            moments: BTreeMap::new(),
            nodes: vec![Vertex {
                id: id.into(),
                label,
                name: name.into(),
                ..Vertex::default()
            }],
            links: Vec::new(),
        }
    }

    fn child(&mut self, parent: &str, kind: &'static str, node: Vertex) {
        // Each child has one owner. Retain existing stage containment link IDs.
        self.links
            .push((node.id.clone(), parent.into(), kind, node.id.clone()));
        self.nodes.push(node);
    }

    fn frame(&mut self, position: &str, idea: &FrameIdea, instance: Option<&Instance>) {
        let root = self.nodes[0].id.clone();
        self.child(
            &root,
            "HAS_FRAME",
            Vertex {
                id: idea.level.into(),
                label: "PipelineFrame",
                name: idea.name.into(),
                coordinate: Some(position.into()),
                beginning: instance.map(|i| i.beginning.clone()),
                end: instance.map(|i| i.end.clone()),
                ..Vertex::default()
            },
        );
    }

    fn component(
        &mut self,
        cell: &ComponentCell<'_>,
        saved: Option<&super::ConceptFrames>,
    ) -> Result<(), FrameError> {
        let driver = cell.driver;
        let owner = format!("{}/{}", cell.frame.level, driver.component);
        let concept = cell.concept()?;
        self.child(
            cell.frame.level,
            "HAS_COMPONENT",
            Vertex {
                id: owner.clone(),
                label: "Component",
                name: driver.component.into(),
                coordinate: Some(cell.coordinate.clone()),
                ..Vertex::default()
            },
        );
        let tables: BTreeSet<_> = match saved {
            Some(frames) => frames.names().collect(),
            None => concept
                .schema
                .tables()
                .map(|(table, _)| table.name())
                .collect(),
        };
        for &table in &tables {
            self.child(
                &owner,
                "HAS_OBJECT_FRAME",
                Vertex {
                    id: format!("{owner}/{table}"),
                    label: "ObjectFrame",
                    name: table.into(),
                    ..Vertex::default()
                },
            );
        }
        for moment in concept.moments {
            let name = moment.name;
            let id = format!("{owner}/moment/{name}");
            self.moments.insert(moment.position, id.clone());
            self.child(
                &owner,
                "HAS_MOMENT",
                Vertex {
                    id: id.clone(),
                    label: "Moment",
                    name: name.into(),
                    coordinate: Some(moment.coordinate()),
                    component: Some(driver.component),
                    question: Some(moment.definition.question),
                    ..Vertex::default()
                },
            );
            for &table in moment.definition.tables {
                if tables.contains(table) {
                    self.links.push((
                        format!("{id}/{table}"),
                        id.clone(),
                        "CONSULTS",
                        format!("{owner}/{table}"),
                    ));
                }
            }
        }
        Ok(())
    }

    /// Orient each line A to U to M for traversal. These are positions in
    /// the Concept. Only a stage's mediation report can establish admission.
    fn connect_axes(&mut self) {
        for (&point, from) in &self.moments {
            for (index, kind) in AXES.into_iter().enumerate() {
                let mut neighbor = point;
                neighbor[index] = match point[index] {
                    "A" => "U",
                    "U" => "M",
                    _ => continue,
                };
                // A stage may end at MetaFrame.
                if let Some(to) = self.moments.get(&neighbor) {
                    self.links
                        .push((format!("{from}/{kind}"), from.clone(), kind, to.clone()));
                }
            }
        }
    }

    fn finish(mut self) -> Result<KnowledgeGraph, FrameError> {
        self.connect_axes();
        let nodes = Table::new("oculus")
            .text("id", self.nodes.iter().map(|n| &n.id))
            .text("label", self.nodes.iter().map(|n| n.label))
            .text("name", self.nodes.iter().map(|n| &n.name))
            .opt_text(
                "coordinate",
                self.nodes.iter().map(|n| n.coordinate.clone()).collect(),
            )
            .opt_text(
                "component",
                self.nodes
                    .iter()
                    .map(|n| n.component.map(str::to_owned))
                    .collect(),
            )
            .opt_text(
                "question",
                self.nodes
                    .iter()
                    .map(|n| n.question.map(str::to_owned))
                    .collect(),
            )
            .opt_text(
                "beginning",
                self.nodes.iter().map(|n| n.beginning.clone()).collect(),
            )
            .opt_text("end", self.nodes.into_iter().map(|n| n.end).collect())
            .build()?;
        let links = Table::new("oculus")
            .text("id", self.links.iter().map(|r| &r.0))
            .text("source", self.links.iter().map(|r| &r.1))
            .text("kind", self.links.iter().map(|r| r.2))
            .text("target", self.links.iter().map(|r| &r.3))
            .build()?;
        KnowledgeGraph::new(nodes, links).map_err(|e| FrameError::refused("oculus", e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataset::{base_frame::api::*, Rows};

    #[test]
    fn each_moment_belongs_to_one_line_in_each_direction() {
        let graph = OCULUS.concept_graph().unwrap();
        for (index, kind) in AXES.into_iter().enumerate() {
            let path = matching(
                node("a").with_label("Moment"),
                [
                    outgoing("left", node("u").with_label("Moment")).with_type(kind),
                    outgoing("right", node("m").with_label("Moment")).with_type(kind),
                ],
            );
            let query = gql_return!(path; a.coordinate as first, u.coordinate as middle,
                m.coordinate as last, a.component as start_name, u.component as pivot, m.component as end_name);
            let result = Statement::new(query, graph.sources())
                .run(None, None)
                .unwrap();
            let rows = Rows::of("test", "lines", &result);
            assert_eq!(rows.len(), 9, "{kind}");
            let mut seen = BTreeSet::new();
            let middles = rows.text("middle").unwrap();
            for (column, slot) in [("first", b'A'), ("middle", b'U'), ("last", b'M')] {
                for (coordinate, middle) in rows.text(column).unwrap().into_iter().zip(&middles) {
                    let mut expected = middle.as_bytes().to_vec();
                    expected[index] = slot;
                    assert_eq!(coordinate.as_bytes(), expected);
                    assert!(seen.insert(coordinate), "{kind}");
                }
            }
            // The same two lines must be available to a Component collector.
            for row in 0..rows.len() {
                let names =
                    ["start_name", "pivot", "end_name"].map(|c| rows.text(c).unwrap()[row].clone());
                for name in &names {
                    let cell = OCULUS.cell(name).unwrap();
                    let expected = match kind {
                        "FRAME_AXIS" => cell.frame_axis,
                        "COMPONENT_AXIS" => cell.component_axis,
                        _ => [cell.driver.component; 3],
                    };
                    assert_eq!(names, expected);
                }
            }
        }
    }

    #[test]
    fn the_declaration_has_27_distinct_coordinates_and_shared_tables() {
        let graph = OCULUS.concept_graph().unwrap();
        let path = matching(
            node("o").with_label("Oculus"),
            [
                outgoing("a", node("f").with_label("PipelineFrame")).with_type("HAS_FRAME"),
                outgoing("b", node("c").with_label("Component")).with_type("HAS_COMPONENT"),
                outgoing("d", node("m").with_label("Moment")).with_type("HAS_MOMENT"),
            ],
        );
        let query = gql_return!(path; m.coordinate as coordinate, m.question as question);
        let result = Statement::new(query, graph.sources())
            .run(None, None)
            .unwrap();
        let rows = Rows::of("test", "moments", &result);
        let coordinates = rows.text("coordinate").unwrap();
        assert_eq!(coordinates.len(), 27);
        assert_eq!(coordinates.iter().collect::<BTreeSet<_>>().len(), 27);
        assert!(rows.text("question").unwrap().iter().all(|s| !s.is_empty()));

        let path = matching(
            node("m").with_label("Moment"),
            [
                outgoing("a", node("t").with_label("ObjectFrame")).with_type("CONSULTS"),
                incoming("b", node("c").with_label("Component")).with_type("HAS_OBJECT_FRAME"),
            ],
        );
        let query =
            gql_return!(path; m.coordinate as coordinate, c.name as owner, t.name as table_name);
        let result = Statement::new(query, graph.sources())
            .run(None, None)
            .unwrap();
        let rows = Rows::of("test", "tables", &result);
        let pairs = rows.text_pairs("coordinate", "table_name").unwrap();
        assert_eq!(
            pairs
                .iter()
                .map(|(id, _)| id)
                .collect::<BTreeSet<_>>()
                .len(),
            27
        );
        for slot in ["UUA", "UUU", "UUM"] {
            assert!(pairs.contains(&(slot.into(), "features".into())));
        }
        assert!(pairs.contains(&("UUM".into(), "dependencies".into())));
        assert!(!pairs.contains(&("UUA".into(), "dependencies".into())));
    }
}
