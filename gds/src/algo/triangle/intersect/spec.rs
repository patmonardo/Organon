use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RelationshipIntersectConfig {
    pub max_degree: u64,
}

impl Default for RelationshipIntersectConfig {
    fn default() -> Self {
        Self {
            max_degree: u64::MAX,
        }
    }
}
