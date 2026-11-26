//! GQL view of a realized LogicFrame Stage and the Components it holds.

use super::{LogicFrame, LogicFrameComponent};
use crate::collections::dataframe::{col, concat_str, lit, GDSDataFrame};
use crate::collections::dataset::{
    base_frame::graph_source::{GraphSources, LinkSource, NodeSource},
    core::{
        folder::{FrameFolder, FrameFolderError},
        frame::{ConceptDriver, FrameError, Instance},
        table::Table,
    },
    corpus::CorpusFrames,
    language::LanguageFrames,
    logic::LogicFrames,
};
use crate::collections::schema::{
    align_dataframe_to_schema, merge_schema_with_options, MergeSchemaOptions,
};

impl LogicFrame {
    /// Inspect the current realized Stage. The dyad nodes carry its instance fingerprints.
    pub fn stage_sources(&self) -> Result<GraphSources, FrameError> {
        let stage = self
            .realized()
            .and_then(|realized| realized.history().last())
            .ok_or_else(|| FrameError::refused("logicframe", "a realized dyad is required"))?;
        let instances = [
            Instance {
                level: "bf".into(),
                beginning: stage.beginning.clone(),
                end: stage.end.clone(),
                mode: None,
            },
            Instance {
                level: "mf".into(),
                beginning: stage.beginning.clone(),
                end: stage.end.clone(),
                mode: None,
            },
            Instance {
                level: "lf".into(),
                beginning: self.lf_beginning().into(),
                end: self
                    .lf_end()
                    .map_err(|error| FrameError::refused("logicframe", error.to_string()))?,
                mode: None,
            },
        ];
        stage_graph(
            &instances,
            [
                CorpusFrames::graph_sources(
                    &self.component_frames(LogicFrameComponent::Corpus)?,
                    "layer_form",
                )?,
                LanguageFrames::graph_sources(
                    &self.component_frames(LogicFrameComponent::Language)?,
                    "judgment_values",
                )?,
                LogicFrames::graph_sources(
                    &self.component_frames(LogicFrameComponent::Logic)?,
                    "proof_evidence",
                )?,
            ],
        )
    }

    /// Read all three Components and instance records from one folder slot.
    /// Folder verification remains a separate operation.
    pub fn saved_stage_sources(
        folder: &FrameFolder,
        stage: usize,
    ) -> Result<GraphSources, FrameFolderError> {
        let instances = folder.read_instances(stage)?;
        Ok(stage_graph(
            &instances,
            [
                CorpusFrames::graph_sources(
                    &folder.concept_frames::<CorpusFrames>("lf", stage)?,
                    "layer_form",
                )?,
                LanguageFrames::graph_sources(
                    &folder.concept_frames::<LanguageFrames>("lf", stage)?,
                    "judgment_values",
                )?,
                LogicFrames::graph_sources(
                    &folder.concept_frames::<LogicFrames>("lf", stage)?,
                    "proof_evidence",
                )?,
            ],
        )?)
    }
}

fn stage_graph(
    instances: &[Instance],
    components: [GraphSources; 3],
) -> Result<GraphSources, FrameError> {
    let c = "logicframe";
    let instance = |level| {
        instances
            .iter()
            .find(|i| i.level == level)
            .ok_or_else(|| FrameError::refused(c, format!("missing {level} instance")))
    };
    let [lf, bf, mf] = [instance("lf")?, instance("bf")?, instance("mf")?];
    let roots = Table::new(c)
        .text("id", ["lf", "bf", "mf", "dyad"])
        .text("label", ["LogicFrame", "BaseFrame", "MetaFrame", "Dyad"])
        .opt_text(
            "beginning",
            vec![
                Some(lf.beginning.clone()),
                Some(bf.beginning.clone()),
                Some(mf.beginning.clone()),
                None,
            ],
        )
        .opt_text(
            "end",
            vec![
                Some(lf.end.clone()),
                Some(bf.end.clone()),
                Some(mf.end.clone()),
                None,
            ],
        )
        .build()?;
    let mut nodes = vec![roots];
    let mut links = Vec::new();
    for (prefix, sources) in ["corpus:", "language:", "logic:"]
        .into_iter()
        .zip(components)
    {
        let scoped = |name| concat_str(&[lit(prefix), col(name)], "", false).alias(name);
        nodes.push(GDSDataFrame::new(
            sources
                .nodes
                .scan()
                .with_columns_exprs(vec![scoped("id")])
                .collect()?,
        ));
        links.push(GDSDataFrame::new(
            sources
                .links
                .scan()
                .with_columns_exprs(vec![scoped("id"), scoped("source"), scoped("target")])
                .collect()?,
        ));
    }
    let mut relations = vec![
        ("lf", "HAS_CORPUS", "corpus:corpus"),
        ("lf", "HAS_LANGUAGE", "language:language"),
        ("lf", "HAS_LOGIC", "logic:logic"),
        ("lf", "HAS_DYAD", "dyad"),
        ("dyad", "HAS_BASE_FRAME", "bf"),
        ("dyad", "HAS_META_FRAME", "mf"),
    ];
    let selected = |table: &GDSDataFrame, label| -> Result<GDSDataFrame, FrameError> {
        Ok(table.filter(col("label").eq(lit(label)))?)
    };
    let modules = selected(&nodes[2], "LanguageModule")?;
    let layers = selected(&nodes[1], "Layer")?;
    let judgments = selected(&nodes[3], "ModuleJudgment")?;
    let bases = selected(&nodes[3], "PremiseBasis")?;
    let module_rows = crate::collections::dataset::core::table::Rows::of(c, "modules", &modules);
    let layer_rows = crate::collections::dataset::core::table::Rows::of(c, "layers", &layers);
    let judgment_rows =
        crate::collections::dataset::core::table::Rows::of(c, "judgments", &judgments);
    let basis_rows = crate::collections::dataset::core::table::Rows::of(c, "premise bases", &bases);
    let modules: std::collections::BTreeMap<_, _> = module_rows
        .text("name")?
        .into_iter()
        .zip(module_rows.text("id")?)
        .collect();
    let layers: std::collections::BTreeMap<_, _> = layer_rows
        .text("name")?
        .into_iter()
        .zip(layer_rows.opt_text("guideline_version")?)
        .zip(layer_rows.text("id")?)
        .collect();
    let judgments = judgment_rows.text("id")?;
    for (id, module) in judgments.iter().zip(judgment_rows.text("name")?) {
        if let Some(target) = modules.get(&module) {
            relations.push((id, "JUDGES_MODULE", target));
        }
    }
    let bases = basis_rows.text("id")?;
    for ((id, layer), guideline) in bases
        .iter()
        .zip(basis_rows.text("layer")?)
        .zip(basis_rows.text("guideline")?)
    {
        if let Some(target) = layers.get(&(layer, Some(guideline))) {
            relations.push((id, "REFERENCES_LAYER", target));
        }
    }
    links.push(
        Table::new(c)
            .text("id", (0..relations.len()).map(|i| format!("stage:{i}")))
            .text("source", relations.iter().map(|r| r.0))
            .text("kind", relations.iter().map(|r| r.1))
            .text("target", relations.iter().map(|r| r.2))
            .build()?,
    );
    Ok(GraphSources::new(
        NodeSource::from_lazy(stack(nodes)?.lazy())?,
        LinkSource::from_lazy(stack(links)?.lazy())?,
    ))
}

/// Keep the component property types and fill absent properties with typed nulls.
fn stack(tables: Vec<GDSDataFrame>) -> Result<GDSDataFrame, FrameError> {
    let schema = tables
        .iter()
        .try_fold(Default::default(), |schema, table| {
            merge_schema_with_options(
                &schema,
                &table.schema(),
                MergeSchemaOptions {
                    strict_types: true,
                    prefer_overlay: false,
                    overlay_order: false,
                },
            )
        })?;
    let mut aligned = tables
        .iter()
        .map(|table| align_dataframe_to_schema(table.dataframe(), &schema, false, true));
    let mut frame = aligned.next().expect("stage supplies graph tables")?;
    for table in aligned {
        frame.vstack_mut(&table?)?;
    }
    Ok(GDSDataFrame::new(frame))
}
