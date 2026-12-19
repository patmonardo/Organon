//! Model interface for ML models in GDS.
//!
//! Adapted from Java GDS Model.java in model-catalog-api.

use std::path::PathBuf;
use std::time::SystemTime;

use super::types::ModelConfig;
use crate::config::CustomInfo;
use crate::types::schema::GraphSchema;

/// Model interface for ML models.
///
/// Generic parameters:
/// - DATA: The model data type
/// - CONFIG: Configuration type implementing ModelConfig
/// - INFO: Custom info type extending CustomInfo
pub trait Model<DATA, CONFIG, INFO>
where
    CONFIG: ModelConfig,
    INFO: CustomInfo,
{
    /// The creator of the model.
    fn creator(&self) -> &str;

    /// Users with whom the model is shared.
    fn shared_with(&self) -> &[String];

    /// The name of the model.
    fn name(&self) -> &str;

    /// The algorithm type.
    fn algo_type(&self) -> &str;

    /// The graph schema used for training.
    fn graph_schema(&self) -> &GraphSchema;

    /// The model data (nullable).
    fn data(&self) -> Option<&DATA>;

    /// The training configuration.
    fn train_config(&self) -> &CONFIG;

    /// The creation time.
    fn creation_time(&self) -> SystemTime;

    /// The GDS version used to create the model.
    fn gds_version(&self) -> &str;

    /// Custom information about the model.
    fn custom_info(&self) -> &INFO;

    /// File location if stored (optional).
    fn file_location(&self) -> Option<&PathBuf>;

    /// Whether the model is loaded (data is not null).
    fn loaded(&self) -> bool {
        self.data().is_some()
    }

    /// Whether the model is stored (file location is present).
    fn stored(&self) -> bool {
        self.file_location().is_some()
    }

    /// Whether the model is published (shared with all users).
    fn is_published(&self) -> bool {
        self.shared_with().contains(&"ALL_USERS".to_string())
    }
}
