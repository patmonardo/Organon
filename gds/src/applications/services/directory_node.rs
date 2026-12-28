//! Read the Directory BaseFrame and standalone Components. Node has no write API.
mod component;
use crate::collections::dataset::{
    base_frame::BaseFrame,
    core::{ConceptDriver, FrameFolder, Rows},
    directory,
    feature::{format_featstruct, parse_featstruct},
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

    #[napi]
    pub fn schemas(&self) -> napi::Result<Vec<SchemaRow>> {
        let frame = directory::schemas(&self.inner).map_err(error)?;
        let rows = Rows::of_base("Directory", "schemas", &frame);
        let paths = rows.text("path").map_err(error)?;
        let names = rows.text("name").map_err(error)?;
        let forms = rows.text("form").map_err(error)?;
        let open = rows.opt_bool("open").map_err(error)?;
        let optional = rows.opt_bool("optional").map_err(error)?;
        Ok(paths
            .into_iter()
            .enumerate()
            .map(|(i, path)| SchemaRow {
                path,
                name: names[i].clone(),
                form: forms[i].clone(),
                open: open[i],
                optional: optional[i],
            })
            .collect())
    }

    #[napi]
    pub fn fields(&self, path: String) -> napi::Result<Vec<FieldRow>> {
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

    /// Include the original standalone Model and any named siblings. Only
    /// the one-row Model tables are needed to link them to their declarations.
    #[napi]
    pub fn models(&self) -> napi::Result<Vec<serde_json::Value>> {
        let mut models = Vec::new();
        let keys = self.folder.model_keys().map_err(error)?;
        for key in std::iter::once(None).chain(keys.iter().map(Some)) {
            let folder = self.selected(key.map(String::as_str))?;
            let data = component::inspect(&folder, "/schemas/MetaFrame/model/model", "data", 0)?;
            if data["state"] == "absent" {
                continue;
            }
            if data["total"] != 1 {
                return Err(error("Expected a single Model record"));
            }
            models.push(serde_json::json!({"key": key, "data": data}));
        }
        Ok(models)
    }

    /// Read a page of saved rows or a summary of the reconstructed Component.
    #[napi]
    pub fn component(
        &self,
        path: String,
        view: String,
        offset: u32,
        key: Option<String>,
    ) -> napi::Result<serde_json::Value> {
        component::inspect(&self.selected(key.as_deref())?, &path, &view, offset)
    }

    /// The Model driver checks the stored object. Its Form judges the supplied
    /// mark independently of any seed, Plan or Pipeline execution.
    #[napi]
    pub fn model(
        &self,
        mark: Option<String>,
        key: Option<String>,
    ) -> napi::Result<Option<serde_json::Value>> {
        use serde_json::json;
        let Some(model) = self
            .selected(key.as_deref())?
            .collect_optional::<ModelFrames>()
            .map_err(error)?
        else {
            return Ok(None);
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
        // Reuse the driver's wire spellings and flattening of nested Form attributes.
        let tables = model.to_frames().map_err(error)?;
        let spec = tables.rows("model", "model").map_err(error)?;
        let attrs = tables.rows("model", "form_attributes").map_err(error)?;
        let paths = attrs.text("path").map_err(error)?;
        let kinds = attrs.text("kind").map_err(error)?;
        let values = attrs.opt_text("value").map_err(error)?;
        let attributes: Vec<_> = (0..paths.len())
            .map(|i| {
                json!({
                    "path": paths[i], "kind": kinds[i], "value": values[i]
                })
            })
            .collect();
        Ok(Some(json!({
            "id": model.spec.id.0,
            "description": model.spec.description,
            "kind": spec.text("kind").map_err(error)?[0],
            "input": spec.text("input").map_err(error)?[0],
            "output": spec.text("output").map_err(error)?[0],
            "attributes": model.schema.as_ref().map(|_| attributes),
            "seed": model.seed.as_ref().map(format_featstruct),
            "seedForce": model.seed_force.as_str(),
            "essence": model.essence.as_ref().map(format_featstruct),
            "check": check,
        })))
    }
}

impl BaseFrameReader {
    fn selected(&self, key: Option<&str>) -> napi::Result<FrameFolder> {
        match key {
            Some(key) => self.folder.for_model(key).map_err(error),
            None => Ok(self.folder.clone()),
        }
    }
}
