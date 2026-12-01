use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RelationshipIntersectConfig {
    #[serde(alias = "max_degree")]
    pub max_degree: u64,
}

impl Default for RelationshipIntersectConfig {
    fn default() -> Self {
        Self {
            max_degree: u64::MAX,
        }
    }
}
