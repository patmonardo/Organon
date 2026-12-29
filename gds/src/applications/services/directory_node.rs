//! Read the Directory BaseFrame and standalone Components. Node has no write API.
mod component;
use crate::collections::dataset::{
    base_frame::BaseFrame,
    core::{catalog::frame_components, idea::OCULUS, FrameFolder, Rows},
    directory,
    feature::{format_featstruct, parse_featstruct, FeatureFrames},
    model::ModelFrames,
};
use napi_derive::napi;

#[napi]
pub struct BaseFrameReader {
    folder: FrameFolder,
    inner: BaseFrame,
}

#[napi(object)]
pub struct SchemaRow {
    pub path: String,
    pub name: String,
    pub form: String,
    pub open: Option<bool>,
    pub optional: Option<bool>,
    pub spec_root: bool,
}

#[napi(object)]
pub struct FieldRow {
    pub field: String,
    pub type_id: String,
    pub dtype: String,
}

fn error(e: impl std::fmt::Display) -> napi::Error {
    napi::Error::from_reason(e.to_string())
}

#[napi]
impl BaseFrameReader {
    #[napi(factory)]
    pub fn open(folder: String) -> napi::Result<Self> {
        let folder = FrameFolder::open_existing(folder).map_err(error)?;
        let inner = folder.load_base().map_err(error)?;
        Ok(Self { folder, inner })
    }

    /// Only the root types come from the Directory graph. Each Component
    /// supplies its own tables, including optional tables with no saved rows.
    #[napi]
    pub fn schemas(&self) -> napi::Result<Vec<SchemaRow>> {
        let frame = directory::registered_types(&self.inner).map_err(error)?;
        let rows = Rows::of_base("Directory", "schemas", &frame);
        let paths = rows.text("path").map_err(error)?;
        let names = rows.text("name").map_err(error)?;
        let forms = rows.text("form").map_err(error)?;
        let open = rows.opt_bool("open").map_err(error)?;
        let optional = rows.opt_bool("optional").map_err(error)?;
        let mut schemas: Vec<_> = paths
            .into_iter()
            .enumerate()
            .map(|(i, path)| SchemaRow {
                path,
                name: names[i].clone(),
                form: forms[i].clone(),
                open: open[i],
                optional: optional[i],
                spec_root: false,
            })
            .collect();
        for component in frame_components() {
            for (table, optional) in component.tables() {
                schemas.push(SchemaRow {
                    path: format!("/schemas/{}/{}/{}", component.frame, component.name, table.name()),
                    name: table.name().into(),
                    form: "object".into(),
                    open: Some(table.is_open()),
                    optional: Some(optional),
                    spec_root: component.spec_table == Some(table.name()),
                });
                // A new Component field may introduce a primitive the saved graph lacks.
                for (_, dtype) in table.columns() {
                    let name = directory::primitive_name(dtype);
                    let path = format!("/schemas/{name}");
                    if !schemas.iter().any(|s| s.path == path) {
                        schemas.push(SchemaRow {
                            path, name, form: dtype.to_string(), open: None, optional: None, spec_root: false,
                        });
                    }
                }
            }
        }
        Ok(schemas)
    }

    #[napi]
    pub fn fields(&self, path: String) -> napi::Result<Vec<FieldRow>> {
        let parts = path.split('/').collect::<Vec<_>>();
        if let ["", "schemas", frame, owner, name] = parts.as_slice() {
            let component = OCULUS.members().into_iter()
                .find(|f| f.name == *frame)
                .and_then(|f| f.concept.members().into_iter().find(|d| d.component == *owner))
                .ok_or_else(|| error("Unknown Component"))?
                .schema();
            let (table, _) = component.tables().find(|(table, _)| table.name() == *name)
                .ok_or_else(|| error("Unknown Component table"))?;
            return Ok(table.columns().iter().map(|(field, dtype)| FieldRow {
                field: field.clone(),
                type_id: format!("/schemas/{}", directory::primitive_name(dtype)),
                dtype: dtype.to_string(),
            }).collect());
        }
        if !matches!(parts.as_slice(), ["", "schemas", _]) {
            return Err(error("Expected a schema path"));
        }
        let frame = directory::fields(&self.inner, &path).map_err(error)?;
        let rows = Rows::of_base("Directory", "fields", &frame);
        let fields = rows.text("field").map_err(error)?;
        let types = rows.text("type_id").map_err(error)?;
        let dtypes = rows.text("dtype").map_err(error)?;
        Ok(fields
            .into_iter()
            .enumerate()
            .map(|(i, field)| FieldRow {
                field,
                type_id: types[i].clone(),
                dtype: dtypes[i].clone(),
            })
            .collect())
    }

    /// Read a page of saved rows or a summary of the reconstructed Component.
    #[napi]
    pub fn component(&self, path: String, view: String, offset: u32) -> napi::Result<serde_json::Value> {
        component::inspect(&self.folder, &path, &view, offset)
    }

    /// The Model driver checks the stored object. Its Form judges the supplied
    /// mark independently of any seed, Plan or Pipeline execution.
    #[napi]
    pub fn model(&self, id: String, mark: Option<String>) -> napi::Result<Option<serde_json::Value>> {
        use serde_json::json;
        let Some(models) = self.folder.collect_optional::<ModelFrames>().map_err(error)? else {
            return Ok(None);
        };
        let Some(model) = models.models.iter().find(|m| m.spec.id.0 == id) else {
            return Ok(None);
        };
        let binding = model.seed_feature();
        let seed = if binding.is_some() {
            let features = self.folder.collect::<FeatureFrames>().map_err(error)?;
            model
                .resolve_seed(&features)
                .map_err(error)?
                .map(format_featstruct)
        } else {
            None
        };
        let check = match (model.schema.as_ref(), mark) {
            (Some(form), Some(text)) => {
                if text.len() > 512 {
                    return Err(error("Expected a short Feature Structure"));
                }
                match parse_featstruct(&text) {
                    Err(e) => Some(json!({"error": e.message()})),
                    Ok(value) => Some(json!({
                        "mark": format_featstruct(&value),
                        "grounds": form.check(&value).iter().map(ToString::to_string).collect::<Vec<_>>(),
                    })),
                }
            }
            _ => None,
        };
        let attributes = model
            .form_attributes()
            .map_err(error)?
            .into_iter()
            .map(|(path, kind, value)| json!({ "path": path, "kind": kind, "value": value }))
            .collect::<Vec<_>>();
        Ok(Some(json!({
            "id": model.spec.id.0,
            "description": model.spec.description,
            "kind": model.kind_name(),
            "input": model.input_name(),
            "output": model.output_name(),
            "planId": model.plan_id,
            "attributes": model.schema.as_ref().map(|_| attributes),
            "seed": seed,
            "seedFeature": binding.map(|(id, _)| id),
            "seedForce": binding.map(|(_, force)| force.as_str()),
            "check": check,
        })))
    }
}
