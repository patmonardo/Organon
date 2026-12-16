//! The Kernel supplies names and modes. Doctrine supplies worked calls.
use std::{collections::BTreeMap, error::Error};

use gds::projection::eval::algorithm::algorithm;
use gds::shell::{ShellComponent, ShellPlan};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
pub struct Guide {
    pub id: String,
    pub title: String,
    pub input: String,
    pub output: String,
    pub calls: Vec<Call>,
}

#[derive(Deserialize)]
pub struct Call {
    pub name: String,
    pub purpose: String,
    pub mode: String,
    pub settings: BTreeMap<String, Value>,
    pub options: BTreeMap<String, String>,
}

impl Guide {
    pub fn plan(&self) -> Result<ShellPlan, Box<dyn Error>> {
        let mut plan = ShellPlan::new();
        for call in &self.calls {
            let component = ShellComponent::named(&call.name)
                .ok_or_else(|| format!("Unknown Component {}", call.name))?;
            let mode = component
                .modes()
                .iter()
                .find(|mode| mode.as_str() == call.mode)
                .ok_or_else(|| format!("Unsupported {} mode for {}", call.mode, call.name))?;
            if !call.settings.keys().eq(call.options.keys()) {
                return Err(format!("Undocumented settings for {}", call.name).into());
            }
            if let Some(spec) = algorithm(&call.name) {
                spec.check(&json!(call.settings))?;
            }
            let mut builder = plan.call(&call.name, *mode)?;
            for (key, value) in &call.settings {
                builder = builder.with(key, value.clone());
            }
            plan = builder.finish();
        }
        Ok(plan)
    }
}

pub fn guides() -> Result<Vec<Guide>, Box<dyn Error>> {
    Ok(serde_json::from_str(include_str!(
        "../../Doctrine/DATASET/shell.json"
    ))?)
}
