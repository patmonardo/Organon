//! First MVC study. One Dataset row describes a design, never a customer's data.
//! GDSL supplies the declarations. The MVC Model licenses their meanings.
//! Only the realized declarations can contribute to a business Form.
use crate::collections::dataframe::{col, lit, pl::NULL, when, GDSExpr};
use crate::collections::dataset::{
    core::{FrameFolder, Rows, Table},
    feature::FeatureFrames,
    meta_frame::MetaFrame,
    model::{Meaning, MeaningSchema},
    prelude::*,
};
use crate::form::Shape;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Debug, Serialize, Deserialize)]
pub struct Field {
    pub id: String,
    pub datatype: String,
    pub kind: String,
    pub required: bool,
    pub unique: bool,
    pub max_length: u32,
}

fn identifier(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_lowercase())
        && s.bytes().all(|c| c.is_ascii_alphanumeric())
        && !matches!(
            s,
            "constructor"
                | "toString"
                | "toLocaleString"
                | "valueOf"
                | "hasOwnProperty"
                | "isPrototypeOf"
                | "propertyIsEnumerable"
        )
}

impl Field {
    fn parse(declaration: &str) -> Result<Self> {
        let parts: Vec<_> = declaration.split_whitespace().collect();
        let [name, datatype, "as", kind, "max", length, rest @ ..] = parts.as_slice() else {
            return Err(format!("Invalid MVC field {declaration}").into());
        };
        let name = name
            .strip_suffix(':')
            .ok_or("Expected a colon after the field")?;
        let id = name.strip_suffix('?').unwrap_or(name);
        let max_length = length.parse::<u32>()?;
        if !identifier(id) || max_length == 0 || !matches!(rest, [] | ["unique"]) {
            return Err(format!("Invalid MVC field {declaration}").into());
        }
        Ok(Self {
            id: id.into(),
            datatype: datatype.to_string(),
            kind: kind.to_string(),
            required: name == id,
            unique: !rest.is_empty(),
            max_length,
        })
    }

    fn mark(&self) -> FeatValue {
        FeatValue::Struct(FeatStruct::Dict(
            [
                ("type".into(), FeatValue::text(&self.datatype)),
                ("kind".into(), FeatValue::text(&self.kind)),
                ("required".into(), FeatValue::Bool(self.required)),
                ("unique".into(), FeatValue::Bool(self.unique)),
                (
                    "maxLength".into(),
                    FeatValue::Number(self.max_length.into()),
                ),
            ]
            .into(),
        ))
    }
}

fn declaration(name: &str, value: GDSExpr, mark: FeatValue) -> JudgmentInput {
    JudgmentInput::required(
        Feature::additive(name, value),
        FeatStruct::Dict([(name.to_string(), mark)].into()),
    )
}

pub fn model(id: &str) -> ModelSpec {
    ModelSpec {
        id: ModelId(id.into()),
        kind: ModelKind::FeatureModel,
        input: ModelView::Features,
        output: ModelView::Features,
        description: None,
    }
}

/// A GDSL design for the language itself. Each component has a known
/// implementation and must name all its inputs before it can run.
pub struct Architecture {
    pub source: String,
    pub schema: MeaningSchema,
    pub components: Vec<String>,
    inputs: BTreeMap<String, Vec<String>>,
}

// These are the input contracts of the available implementations. The GDSL
// selects components, their order and the vocabulary for this application.
fn required_providers(name: &str) -> Result<&'static [&'static str]> {
    Ok(match name {
        "Kernel.Program" => &["MVC"],
        "Kernel.Form" => &["Kernel.Program"],
        "Agent.Zod" => &["Kernel.Form"],
        "Agent.Record" | "Agent.Prisma" | "Agent.Form" => &["Agent.Zod"],
        "Agent.Table" | "Agent.Context" => &["Agent.Record"],
        "Agent.View" => &["Agent.Form", "Agent.Table"],
        "Agent.Controller" => &["Agent.View", "Agent.Prisma", "Agent.Record"],
        "Agent.Next" => &["Agent.Controller"],
        _ => return Err(format!("Unknown MVC component {name}").into()),
    })
}

impl Architecture {
    pub fn parse(source: &str) -> Result<Self> {
        let program = DatasetToolChain::program_features_from_gdsl_source(source)?;
        let lines: Vec<_> = source
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.starts_with("//"))
            .map(|s| s.strip_suffix(';').unwrap_or(s))
            .collect();
        if !lines.starts_with(&["module organon.mvc", "use GDSL", "concept MVC"])
            || lines.len() != program.features.len()
        {
            return Err("Expected the MVC architecture in GDSL".into());
        }
        let mut field = MeaningSchema::new()
            .flag("required")
            .flag("unique")
            .number("maxLength");
        let mut operations = Vec::new();
        let mut components = Vec::new();
        let mut graph = BTreeMap::new();
        for line in &lines[3..] {
            let words: Vec<_> = line.split_whitespace().collect();
            match words.as_slice() {
                ["subfeature", key @ ("kind:" | "type:"), atoms @ ..]
                    if !atoms.is_empty() && atoms.iter().all(|s| identifier(s)) =>
                {
                    let key = key.trim_end_matches(':');
                    if field.entries().contains_key(key)
                        || atoms.iter().collect::<BTreeSet<_>>().len() != atoms.len()
                    {
                        return Err(format!("Duplicate MVC vocabulary in {line}").into());
                    }
                    field = field.atoms(key, atoms.iter().copied());
                }
                ["procedure", op] if identifier(op) && !operations.contains(op) => {
                    operations.push(*op)
                }
                ["derive", name, "=", inputs @ ..] => {
                    if required_providers(name)?
                        .iter()
                        .any(|p| !inputs.contains(p))
                        || inputs.iter().collect::<BTreeSet<_>>().len() != inputs.len()
                        || (inputs.contains(&"MVC") && *name != "Kernel.Program")
                        || components.iter().any(|c| c == name)
                        || inputs
                            .iter()
                            .any(|p| *p != "MVC" && !components.iter().any(|c| c == p))
                    {
                        return Err(format!("Invalid or missing providers for {line}").into());
                    }
                    graph.insert(
                        name.to_string(),
                        inputs.iter().map(|s| s.to_string()).collect(),
                    );
                    components.push(name.to_string());
                }
                _ => return Err(format!("Invalid MVC architecture declaration {line}").into()),
            }
        }
        if !field.entries().contains_key("type")
            || !field.entries().contains_key("kind")
            || operations.is_empty()
            || components.is_empty()
        {
            return Err("Incomplete MVC vocabulary or architecture".into());
        }
        Ok(Self {
            source: source.into(),
            schema: MeaningSchema::new()
                .node("field", field)
                .atoms("procedure", operations),
            components,
            inputs: graph,
        })
    }

    pub fn language(&self) -> Result<MetaFrame> {
        let input = Table::new("SDSL")
            .text("language", ["MVC"])
            .text("architecture", [self.source.as_str()])
            .build()?;
        let mut vocabulary = self
            .schema
            .entries()
            .iter()
            .map(|(name, meaning)| {
                Ok(JudgmentInput::contingent(Feature::additive(
                    name,
                    lit(serde_json::to_string(meaning)?),
                )))
            })
            .collect::<Result<Vec<_>>>()?;
        for name in &self.components {
            let mut ready = lit(true);
            for provider in &self.inputs[name] {
                ready = if *provider == "MVC" {
                    col("field")
                        .is_not_null()
                        .and(col("procedure").is_not_null())
                } else {
                    ready.and(col(provider).is_not_null())
                };
            }
            vocabulary.push(JudgmentInput::contingent(Feature::additive(
                name,
                when(ready).then(lit(name.clone())).otherwise(lit(NULL)),
            )));
        }
        Ok(MetaFrame::build(
            model("MVC"),
            None,
            vocabulary,
            Plan::from_dataset(Dataset::new(input)).named("define MVC vocabulary and components"),
        )?
        .with_schema(self.schema.clone()))
    }

    /// Use the declared graph in the program Dataset too. At this stage the
    /// two Kernel components have already yielded the record and its Shape.
    pub fn artifact(&self, name: &str, text: String) -> JudgmentInput {
        let ready = self.inputs[name].iter().fold(lit(true), |all, provider| {
            let column = match provider.as_str() {
                "Kernel.Program" => "record",
                "Kernel.Form" => "shape",
                other => other,
            };
            all.and(col(column).is_not_null())
        });
        JudgmentInput::contingent(Feature::additive(
            name,
            when(ready).then(lit(text)).otherwise(lit(NULL)),
        ))
    }

    pub fn read(folder: &FrameFolder) -> Result<Self> {
        folder.verify()?;
        let saved = folder.resume()?;
        if saved.model.spec.id.0 != "MVC" {
            return Err("Expected the MVC language Dataset".into());
        }
        let rows = Rows::of("MVC", "language", saved.appearance.table());
        let design = Self::parse(&rows.text("architecture")?[0])?;
        if saved.model.schema.as_ref() != Some(&design.schema) {
            return Err("MVC vocabulary differs from its architecture".into());
        }
        for component in &design.components {
            if rows.text(component)? != [component.clone()] {
                return Err(format!("Missing MVC component {component}").into());
            }
        }
        Ok(design)
    }
}

/// Restrict the general, permissive GDSL reader to one complete MVC module.
/// A line lost during lowering must never silently disappear from a design.
pub fn prepare(design: &Architecture, source: &str) -> Result<MetaFrame> {
    let language = &design.schema;
    let program = DatasetToolChain::program_features_from_gdsl_source(source)?;
    let lines: Vec<_> = source
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.starts_with("//"))
        .map(|s| s.strip_suffix(';').unwrap_or(s))
        .collect();
    let [label] = program.selected_forms.as_slice() else {
        return Err("Expected one MVC concept".into());
    };
    let module = &program.program_name;
    if !label.starts_with(|c: char| c.is_ascii_uppercase())
        || !label.bytes().all(|c| c.is_ascii_alphanumeric())
        || !module.split('.').all(identifier)
        || lines.len() != program.features.len()
        || !lines.starts_with(&[
            &format!("module {module}"),
            "use MVC",
            &format!("concept {label}"),
        ])
    {
        return Err("Expected module, use MVC, one named concept and only MVC declarations".into());
    }
    let mut schema = MeaningSchema::new();
    let Meaning::Node(field_schema) = language
        .entries()
        .get("field")
        .ok_or("Missing MVC field rule")?
    else {
        return Err("Expected an MVC field schema".into());
    };
    let Meaning::Atoms(operations) = language
        .entries()
        .get("procedure")
        .ok_or("Missing MVC procedure rule")?
    else {
        return Err("Expected MVC procedure names".into());
    };
    let mut marks = Vec::new();
    let mut fields = BTreeSet::new();
    let mut plans = Vec::new();
    for (line, feature) in lines[3..].iter().zip(&program.features[3..]) {
        if let Some(value) = feature.value.strip_prefix("subfeature::") {
            let field = Field::parse(value)?;
            if !fields.insert(field.id.clone()) {
                return Err(format!("Duplicate field {}", field.id).into());
            }
            let name = format!("field_{}", field.id);
            schema = schema.node(&name, field_schema.clone());
            marks.push(declaration(
                &name,
                lit(serde_json::to_string(&field)?),
                field.mark(),
            ));
        } else if let Some(op) = feature.value.strip_prefix("procedure::") {
            if !identifier(op) || *line != format!("procedure {op}") || plans.contains(&op) {
                return Err(format!("Invalid or duplicate MVC procedure {line}").into());
            }
            plans.push(op);
        } else {
            return Err(format!("Unsupported MVC declaration {line}").into());
        }
    }
    if fields.is_empty()
        || plans.is_empty()
        || (plans.contains(&"search") && !plans.contains(&"list"))
    {
        return Err("MVC needs fields and procedures. Search requires List.".into());
    }
    // The record SDK's List, Search, Create and Edit use all the fields in
    // this profile. Delete uses only the route-bound ID. A refused provider
    // must remain visible to Plan so it can explain any dependent refusals.
    let complete = fields.iter().fold(lit(true), |all, id| {
        all.and(col(&format!("field_{id}")).is_not_null())
    });
    for op in plans {
        let name = format!("plan_{op}");
        schema = schema.atoms(&name, operations.iter().cloned());
        let value = match op {
            "delete" => lit(op.to_owned()),
            _ => when(complete.clone())
                .then(lit(op.to_owned()))
                .otherwise(lit(NULL)),
        };
        marks.push(declaration(&name, value, FeatValue::text(op)));
    }
    let table = Table::new("MVC")
        .text("architecture", [design.source.as_str()])
        .text("mvc_schema", [serde_json::to_string(language)?])
        .text("gdsl", [source])
        .text("module", [module])
        .text("concept", [label])
        .build()?;
    Ok(MetaFrame::build(
        model("MVC.Program"),
        None,
        marks,
        Plan::from_dataset(Dataset::new(table)).named("admit declarations"),
    )?
    .with_schema(schema))
}

/// Recover the ordered record from a saved design. Never project a partial
/// record after a refusal, even when the missing field was optional on input.
#[derive(Debug, Serialize, Deserialize)]
pub struct Record {
    pub module: String,
    pub concept: String,
    pub fields: Vec<Field>,
    pub plans: Vec<String>,
}

impl Record {
    pub fn from_design(folder: &FrameFolder) -> Result<Self> {
        folder.verify()?;
        if folder.read_model(0)?.spec.id.0 != "MVC.Program" {
            return Err("Expected an MVC design at stage 0".into());
        }
        let dataset = folder.read_appearance(0)?;
        let features: FeatureFrames = folder.read_concept("mf", 0)?;
        let rows = Rows::of("MVC", "design", &dataset);
        if rows.len() != 1 {
            return Err("Expected one design".into());
        }
        let cell = |name: &str| rows.text(name).map(|mut values| values.remove(0));
        let mut record = Self {
            module: cell("module")?,
            concept: cell("concept")?,
            fields: vec![],
            plans: vec![],
        };
        for feature in features.features {
            let name = &feature.name;
            if feature.status != "admitted" {
                return Err(format!(
                    "Refused {name}: {}",
                    feature.ground.unwrap_or(feature.status)
                )
                .into());
            }
            if name.starts_with("field_") {
                record.fields.push(serde_json::from_str(&cell(name)?)?);
            } else if name.starts_with("plan_") {
                record.plans.push(cell(name)?);
            } else {
                return Err(format!("Unexpected MVC feature {name}").into());
            }
        }
        Ok(record)
    }

    pub fn shape(&self) -> Shape {
        let mut shape = Shape::default();
        for field in &self.fields {
            if field.required {
                shape.required_fields.push(field.id.clone());
            } else {
                shape.optional_fields.push(field.id.clone());
            }
            shape
                .type_constraints
                .insert(field.id.clone(), field.datatype.clone());
            shape
                .validation_rules
                .insert(field.id.clone(), field.kind.clone());
        }
        shape
    }
}
