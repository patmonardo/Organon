use super::hyperparameter::ConcreteParameter;
use super::hyperparameter::DoubleRangeParameter;
use super::hyperparameter::IntegerRangeParameter;
use super::hyperparameter::NumericalRangeParameter;
use super::parameter_parser::parse_concrete_parameters;
use super::parameter_parser::parse_range_parameters;
use crate::ml::decision_tree::ClassifierImpurityCriterionType;
use crate::ml::gradient_descent::GradientDescentConfig;
use crate::ml::models::linear_regression::LinearRegressionTrainConfig;
use crate::ml::models::logistic_regression::LogisticRegressionTrainConfig;
use crate::ml::models::mlp::MLPClassifierTrainConfig;
use crate::ml::models::random_forest::{
    RandomForestClassifierTrainerConfig, RandomForestConfig, RandomForestRegressorTrainerConfig,
};
use crate::ml::models::svm::{SVMClassifierTrainConfig, SVMKernelType};
use crate::ml::models::{TrainerConfig, TrainingMethod};
use std::collections::{HashMap, HashSet};

const EPSILON: f64 = 1e-8;
pub const LOG_SCALE_PARAMETERS: &[&str] =
    &["penalty", "learningRate", "learning_rate", "tolerance"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NonNumericParameterType {
    String,
    List,
}

pub fn is_log_scale_parameter(key: &str) -> bool {
    LOG_SCALE_PARAMETERS.contains(&key)
}

pub fn non_numeric_parameter_type(key: &str) -> Option<NonNumericParameterType> {
    match key {
        "criterion" | "kernel" => Some(NonNumericParameterType::String),
        "hiddenLayerSizes" | "hidden_layer_sizes" => Some(NonNumericParameterType::List),
        "classWeights" | "class_weights" => Some(NonNumericParameterType::List),
        _ => None,
    }
}

#[derive(Clone)]
pub struct TunableTrainerConfig {
    concrete_parameters: HashMap<String, Box<dyn ConcreteParameter>>,
    double_ranges: HashMap<String, DoubleRangeParameter>,
    integer_ranges: HashMap<String, IntegerRangeParameter>,
    method: TrainingMethod,
}

impl TunableTrainerConfig {
    pub fn of(
        user_input: &HashMap<String, serde_json::Value>,
        method: TrainingMethod,
    ) -> Result<Self, String> {
        let defaults = try_create_trainer_config_from_map(HashMap::new(), method)?.to_map();
        let input_with_defaults = merge_parameters(user_input, &defaults);
        let range_parameters = parse_range_parameters(&input_with_defaults)?;
        let concrete_parameters = parse_concrete_parameters(&input_with_defaults)?;
        let config = Self {
            concrete_parameters,
            double_ranges: range_parameters.double_ranges().clone(),
            integer_ranges: range_parameters.integer_ranges().clone(),
            method,
        };

        // Validate combinations of range endpoints before the optimizer samples them.
        config.try_corner_case_configs()?;
        Ok(config)
    }

    pub fn concrete_parameters(&self) -> &HashMap<String, Box<dyn ConcreteParameter>> {
        &self.concrete_parameters
    }

    pub fn double_ranges(&self) -> &HashMap<String, DoubleRangeParameter> {
        &self.double_ranges
    }

    pub fn integer_ranges(&self) -> &HashMap<String, IntegerRangeParameter> {
        &self.integer_ranges
    }

    pub fn training_method(&self) -> TrainingMethod {
        self.method
    }

    pub fn is_concrete(&self) -> bool {
        self.double_ranges.is_empty() && self.integer_ranges.is_empty()
    }

    pub fn materialize(
        &self,
        hyper_parameter_values: HashMap<String, serde_json::Value>,
    ) -> Box<dyn TrainerConfig> {
        self.try_materialize(hyper_parameter_values)
            .unwrap_or_else(|error| panic!("Invalid trainer configuration: {error}"))
    }

    pub fn try_materialize(
        &self,
        hyper_parameter_values: HashMap<String, serde_json::Value>,
    ) -> Result<Box<dyn TrainerConfig>, String> {
        let concrete_parameters = self
            .concrete_parameters
            .iter()
            .map(|(key, value)| (key.clone(), value.value().to_json()))
            .collect();
        let materialized_map = merge_parameters(&hyper_parameter_values, &concrete_parameters);
        try_create_trainer_config_from_map(materialized_map, self.method)
    }

    pub fn stream_corner_case_configs(&self) -> Vec<Box<dyn TrainerConfig>> {
        self.try_corner_case_configs()
            .unwrap_or_else(|error| panic!("Invalid trainer configuration: {error}"))
    }

    fn try_corner_case_configs(&self) -> Result<Vec<Box<dyn TrainerConfig>>, String> {
        enum RangeKind {
            Double(DoubleRangeParameter),
            Integer(IntegerRangeParameter),
        }

        let mut range_parameters: Vec<(String, RangeKind)> = Vec::new();
        for (key, value) in &self.double_ranges {
            range_parameters.push((key.clone(), RangeKind::Double(value.clone())));
        }
        for (key, value) in &self.integer_ranges {
            range_parameters.push((key.clone(), RangeKind::Integer(value.clone())));
        }

        let number_of_hyper_parameters = range_parameters.len();
        if number_of_hyper_parameters > 20 {
            return Err("Currently at most 20 hyperparameters are supported".to_string());
        }

        let mut configs = Vec::new();
        for mask in 0..(1usize << number_of_hyper_parameters) {
            let mut hyper_parameter_values = HashMap::new();
            for (idx, (key, range)) in range_parameters.iter().enumerate() {
                let use_min = (mask >> idx) & 1 == 0;
                let value = match range {
                    RangeKind::Double(range) => {
                        // Gamma's endpoints can be validated directly. An epsilon
                        // offset can cross zero or leave a narrow positive range.
                        let inset =
                            if self.method == TrainingMethod::SVMClassification && key == "gamma" {
                                0.0
                            } else {
                                EPSILON
                            };
                        let value = if use_min {
                            range.min() + inset
                        } else {
                            range.max() - inset
                        };
                        serde_json::Value::Number(serde_json::Number::from_f64(value).unwrap())
                    }
                    RangeKind::Integer(range) => serde_json::Value::Number(
                        if use_min { range.min() } else { range.max() }.into(),
                    ),
                };
                hyper_parameter_values.insert(key.clone(), value);
            }
            configs.push(self.try_materialize(hyper_parameter_values)?);
        }

        Ok(configs)
    }

    pub fn to_map(&self) -> HashMap<String, serde_json::Value> {
        let mut result = HashMap::new();
        self.concrete_parameters.iter().for_each(|(key, value)| {
            result.insert(key.clone(), value.value().to_json());
        });
        self.double_ranges.iter().for_each(|(key, value)| {
            result.insert(
                key.clone(),
                serde_json::Value::Object(value.to_map().into_iter().collect()),
            );
        });
        self.integer_ranges.iter().for_each(|(key, value)| {
            result.insert(
                key.clone(),
                serde_json::Value::Object(value.to_map().into_iter().collect()),
            );
        });
        result.insert(
            "methodName".to_string(),
            serde_json::Value::String(training_method_name(self.method).to_string()),
        );
        result
    }
}

fn canonical_parameter_name(key: &str) -> &str {
    match key {
        "batch_size" => "batchSize",
        "learning_rate" => "learningRate",
        "min_epochs" => "minEpochs",
        "max_epochs" => "maxEpochs",
        "focus_weight" => "focusWeight",
        "class_weights" => "classWeights",
        "max_passes" => "maxPasses",
        "max_iterations" => "maxIterations",
        "hidden_layer_sizes" => "hiddenLayerSizes",
        "max_features_ratio" => "maxFeaturesRatio",
        "num_samples_ratio" => "numberOfSamplesRatio",
        "num_decision_trees" => "numberOfDecisionTrees",
        "max_depth" => "maxDepth",
        "min_samples_split" => "minSamplesSplit",
        "min_samples_leaf" => "minSamplesLeaf",
        _ => key,
    }
}

fn merge_parameters(
    explicit: &HashMap<String, serde_json::Value>,
    defaults: &HashMap<String, serde_json::Value>,
) -> HashMap<String, serde_json::Value> {
    let explicit_names: HashSet<_> = explicit
        .keys()
        .map(|key| canonical_parameter_name(key))
        .collect();
    defaults
        .iter()
        .filter(|(key, _)| !explicit_names.contains(canonical_parameter_name(key)))
        .chain(explicit.iter().filter(|(key, _)| {
            let canonical = canonical_parameter_name(key);
            key.as_str() == canonical || !explicit.contains_key(canonical)
        }))
        .filter(|(key, value)| !matches!(key.as_str(), "methodName" | "method") && !value.is_null())
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect()
}

fn training_method_name(method: TrainingMethod) -> &'static str {
    match method {
        TrainingMethod::LogisticRegression => "LogisticRegression",
        TrainingMethod::RandomForestClassification => "RandomForestClassification",
        TrainingMethod::SVMClassification => "SVMClassification",
        TrainingMethod::MLPClassification => "MLPClassification",
        TrainingMethod::LinearRegression => "LinearRegression",
        TrainingMethod::RandomForestRegression => "RandomForestRegression",
    }
}

pub fn create_trainer_config_from_map(
    config_map: HashMap<String, serde_json::Value>,
    method: TrainingMethod,
) -> Box<dyn TrainerConfig> {
    try_create_trainer_config_from_map(config_map, method)
        .unwrap_or_else(|error| panic!("Invalid trainer configuration: {error}"))
}

pub fn try_create_trainer_config_from_map(
    config_map: HashMap<String, serde_json::Value>,
    method: TrainingMethod,
) -> Result<Box<dyn TrainerConfig>, String> {
    let parameters = merge_parameters(&config_map, &HashMap::new())
        .into_iter()
        .map(|(key, value)| (canonical_parameter_name(&key).to_owned(), value))
        .collect();
    let config: Box<dyn TrainerConfig> = match method {
        TrainingMethod::LogisticRegression => Box::new(logistic_regression_from_map(&parameters)?),
        TrainingMethod::RandomForestClassification => {
            Box::new(random_forest_classifier_from_map(&parameters)?)
        }
        TrainingMethod::SVMClassification => Box::new(svm_classifier_from_map(&parameters)?),
        TrainingMethod::MLPClassification => Box::new(mlp_classifier_from_map(&parameters)?),
        TrainingMethod::LinearRegression => Box::new(linear_regression_from_map(&parameters)?),
        TrainingMethod::RandomForestRegression => {
            Box::new(random_forest_regressor_from_map(&parameters)?)
        }
    };
    Ok(config)
}

fn logistic_regression_from_map(
    map: &HashMap<String, serde_json::Value>,
) -> Result<LogisticRegressionTrainConfig, String> {
    let mut config = LogisticRegressionTrainConfig::default();
    if let Some(value) = get_f64(map, "penalty") {
        config.penalty = value;
    }
    if let Some(value) = get_usize(map, "batchSize")? {
        config.batch_size = value;
    }
    if let Some(value) = get_f64(map, "learningRate") {
        config.learning_rate = value;
    }
    if let Some(value) = get_usize(map, "maxEpochs")? {
        config.max_epochs = value;
    }
    if let Some(value) = get_f64(map, "tolerance") {
        config.tolerance = value;
    }
    if let Some(value) = get_f64(map, "focusWeight") {
        config.focus_weight = value;
    }
    if let Some(values) = get_vec_f64(map, "classWeights") {
        config.class_weights = Some(values);
    }
    Ok(config)
}

fn svm_classifier_from_map(
    map: &HashMap<String, serde_json::Value>,
) -> Result<SVMClassifierTrainConfig, String> {
    let mut config = SVMClassifierTrainConfig::default();

    config.kernel = match map.get("kernel") {
        Some(value) if value.as_str() == Some("rbf") => {
            let gamma = get_f64(map, "gamma")
                .filter(|gamma| gamma.is_finite() && *gamma > 0.0)
                .ok_or_else(|| {
                    "SVM kernel `rbf` requires a finite, positive `gamma`.".to_string()
                })?;
            SVMKernelType::Rbf { gamma }
        }
        Some(value) if value.as_str() != Some("linear") => {
            return Err(format!(
                "SVM `kernel` must be `linear` or `rbf` (got {value})."
            ));
        }
        _ => {
            if map.contains_key("gamma") {
                return Err("SVM `gamma` requires kernel `rbf`.".to_string());
            }
            SVMKernelType::Linear
        }
    };

    if let Some(value) = get_f64(map, "c") {
        config.c = value;
    }
    if let Some(value) = get_f64(map, "tolerance") {
        config.tolerance = value;
    }
    if let Some(value) = get_usize(map, "maxPasses")? {
        config.max_passes = value;
    }
    if let Some(value) = get_usize(map, "maxIterations")? {
        config.max_iterations = value;
    }

    Ok(config)
}

fn linear_regression_from_map(
    map: &HashMap<String, serde_json::Value>,
) -> Result<LinearRegressionTrainConfig, String> {
    let mut builder = GradientDescentConfig::builder();
    if let Some(value) = get_usize(map, "batchSize")? {
        builder.batch_size(value);
    }
    if let Some(value) = get_usize(map, "minEpochs")? {
        builder.min_epochs(value);
    }
    if let Some(value) = get_usize(map, "patience")? {
        builder.patience(value);
    }
    if let Some(value) = get_usize(map, "maxEpochs")? {
        builder.max_epochs(value);
    }
    if let Some(value) = get_f64(map, "tolerance") {
        builder.tolerance(value);
    }
    if let Some(value) = get_f64(map, "learningRate") {
        builder.learning_rate(value);
    }

    let gradient = builder.build().map_err(|error| error.to_string())?;
    let mut config = LinearRegressionTrainConfig::new(gradient, 0.0);
    if let Some(value) = get_f64(map, "penalty") {
        config.set_penalty(value);
    }
    Ok(config)
}

fn mlp_classifier_from_map(
    map: &HashMap<String, serde_json::Value>,
) -> Result<MLPClassifierTrainConfig, String> {
    let mut config = MLPClassifierTrainConfig::default();
    if let Some(value) = get_usize(map, "batchSize")? {
        config.batch_size = value;
    }
    if let Some(value) = get_usize(map, "minEpochs")? {
        config.min_epochs = value;
    }
    if let Some(value) = get_usize(map, "patience")? {
        config.patience = value;
    }
    if let Some(value) = get_usize(map, "maxEpochs")? {
        config.max_epochs = value;
    }
    if let Some(value) = get_f64(map, "tolerance") {
        config.tolerance = value;
    }
    if let Some(value) = get_f64(map, "learningRate") {
        config.learning_rate = value;
    }
    if let Some(value) = get_f64(map, "penalty") {
        config.penalty = value;
    }
    if let Some(value) = get_f64(map, "focusWeight") {
        config.focus_weight = value;
    }
    if let Some(values) = get_vec_f64(map, "classWeights") {
        config.class_weights = values;
    }
    if let Some(values) = get_vec_usize(map, "hiddenLayerSizes")? {
        config.hidden_layer_sizes = values;
    }
    Ok(config)
}

fn random_forest_classifier_from_map(
    map: &HashMap<String, serde_json::Value>,
) -> Result<RandomForestClassifierTrainerConfig, String> {
    let mut config = RandomForestClassifierTrainerConfig {
        forest: random_forest_config_from_map(map)?,
        criterion: ClassifierImpurityCriterionType::Gini,
    };
    if let Some(value) = get_string(map, "criterion") {
        if let Ok(parsed) = ClassifierImpurityCriterionType::parse(&value) {
            config.criterion = parsed;
        }
    }
    Ok(config)
}

fn random_forest_regressor_from_map(
    map: &HashMap<String, serde_json::Value>,
) -> Result<RandomForestRegressorTrainerConfig, String> {
    Ok(RandomForestRegressorTrainerConfig {
        forest: random_forest_config_from_map(map)?,
    })
}

fn random_forest_config_from_map(
    map: &HashMap<String, serde_json::Value>,
) -> Result<RandomForestConfig, String> {
    let mut config = RandomForestConfig::default();
    if let Some(value) = get_f64(map, "maxFeaturesRatio") {
        config.max_features_ratio = Some(value);
    }
    if let Some(value) = get_f64(map, "numberOfSamplesRatio") {
        config.num_samples_ratio = value;
    }
    if let Some(value) = get_usize(map, "numberOfDecisionTrees")? {
        config.num_decision_trees = value;
    }
    if let Some(value) = get_usize(map, "maxDepth")? {
        config.max_depth = value;
    }
    if let Some(value) = get_usize(map, "minSamplesSplit")? {
        config.min_samples_split = value;
    }
    if let Some(value) = get_usize(map, "minSamplesLeaf")? {
        config.min_samples_leaf = value;
    }
    Ok(config)
}

fn get_f64(map: &HashMap<String, serde_json::Value>, key: &str) -> Option<f64> {
    map.get(key)?.as_f64()
}

fn get_usize(map: &HashMap<String, serde_json::Value>, key: &str) -> Result<Option<usize>, String> {
    map.get(key).map(|value| read_usize(key, value)).transpose()
}

fn read_usize(key: &str, value: &serde_json::Value) -> Result<usize, String> {
    value
        .as_u64()
        .filter(|&integer| integer <= i32::MAX as u64)
        .and_then(|integer| usize::try_from(integer).ok())
        .ok_or_else(|| {
            format!(
                "Parameter `{key}` must be an integer between 0 and {} (got {value}).",
                i32::MAX
            )
        })
}

fn get_string(map: &HashMap<String, serde_json::Value>, key: &str) -> Option<String> {
    map.get(key)?.as_str().map(str::to_owned)
}

fn get_vec_f64(map: &HashMap<String, serde_json::Value>, key: &str) -> Option<Vec<f64>> {
    map.get(key)?
        .as_array()?
        .iter()
        .map(serde_json::Value::as_f64)
        .collect()
}

fn get_vec_usize(
    map: &HashMap<String, serde_json::Value>,
    key: &str,
) -> Result<Option<Vec<usize>>, String> {
    let Some(value) = map.get(key) else {
        return Ok(None);
    };
    let values = value
        .as_array()
        .ok_or_else(|| format!("Parameter `{key}` must be a list of integers."))?;
    values
        .iter()
        .map(|value| read_usize(key, value))
        .collect::<Result<_, _>>()
        .map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ml::models::automl::RandomSearch;
    use serde_json::json;

    #[test]
    fn explicit_parameters_override_defaults_under_either_spelling() {
        let forest = TunableTrainerConfig::of(
            &HashMap::from([("num_decision_trees".to_string(), json!(7))]),
            TrainingMethod::RandomForestClassification,
        )
        .unwrap();
        let config = forest.materialize(HashMap::new());
        assert_eq!(config.to_map()["numberOfDecisionTrees"], json!(7));
        assert_eq!(
            forest
                .materialize(HashMap::from([(
                    "numberOfDecisionTrees".to_string(),
                    json!(9)
                )]))
                .to_map()["numberOfDecisionTrees"],
            json!(9)
        );

        let logistic = TunableTrainerConfig::of(
            &HashMap::from([("batchSize".to_string(), json!(17))]),
            TrainingMethod::LogisticRegression,
        )
        .unwrap();
        assert_eq!(
            logistic.materialize(HashMap::new()).to_map()["batch_size"],
            json!(17)
        );
    }

    #[test]
    fn random_search_uses_the_explicit_integer_range() {
        let method = TrainingMethod::RandomForestRegression;
        let config = TunableTrainerConfig::of(
            &HashMap::from([("num_decision_trees".to_string(), json!({"range": [2, 5]}))]),
            method,
        )
        .unwrap();
        let trials = RandomSearch::new(HashMap::from([(method, vec![config])]), 8, 42)
            .map(|config| config.to_map()["numberOfDecisionTrees"].as_u64().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(trials.len(), 8);
        assert!(trials.iter().all(|count| (2..5).contains(count)));
    }

    #[test]
    fn invalid_integer_values_report_the_parameter_before_training() {
        let method = TrainingMethod::RandomForestRegression;
        for value in [
            json!(-1),
            json!(1.5),
            json!(u64::MAX),
            json!(4_294_967_298_u64),
        ] {
            let input = HashMap::from([("num_decision_trees".to_string(), value)]);
            let error = TunableTrainerConfig::of(&input, method).err().unwrap();
            assert!(error.contains("integer"), "{error}");
            let error = try_create_trainer_config_from_map(input, method)
                .err()
                .unwrap();
            assert!(error.contains("numberOfDecisionTrees"), "{error}");
        }
        for bounds in [json!([-1, 8]), json!([3, 3]), json!([2, 4_294_967_298_u64])] {
            let input =
                HashMap::from([("num_decision_trees".to_string(), json!({"range": bounds}))]);
            let error = TunableTrainerConfig::of(&input, method).err().unwrap();
            assert!(
                error.contains("num_decision_trees") || error.contains("numberOfDecisionTrees"),
                "{error}"
            );
        }
        for widths in [json!([4, -1]), json!([4, 4_294_967_298_u64])] {
            let input = HashMap::from([("hidden_layer_sizes".to_string(), widths)]);
            let error = TunableTrainerConfig::of(&input, TrainingMethod::MLPClassification)
                .err()
                .unwrap();
            assert!(
                error.contains("hidden_layer_sizes") || error.contains("hiddenLayerSizes"),
                "{error}"
            );
        }
    }

    #[test]
    fn svm_kernel_config_round_trips_through_auto_ml_and_training() {
        use crate::collections::HugeIntArray;
        use crate::ml::metrics::ModelSpecificMetricsHandler;
        use crate::ml::models::svm::SVMClassifierData;
        use crate::ml::models::{ClassifierTrainerFactory, DenseFeatures};
        use crate::task::concurrency::{Concurrency, TerminationFlag};
        use crate::task::progress::NoopProgressTracker;
        use std::sync::Arc;

        let method = TrainingMethod::SVMClassification;
        let features = DenseFeatures::new(vec![vec![0.0], vec![1.0]]);
        let labels = HugeIntArray::from_vec(vec![0, 1]);
        for kernel in [SVMKernelType::Linear, SVMKernelType::Rbf { gamma: 0.75 }] {
            let config = SVMClassifierTrainConfig {
                kernel: kernel.clone(),
                ..Default::default()
            };
            let original = config.to_map();
            let tunable = TunableTrainerConfig::of(&original, method).unwrap();
            let candidate = RandomSearch::new(HashMap::from([(method, vec![tunable])]), 0, 42)
                .next()
                .unwrap();
            let restored = try_create_trainer_config_from_map(candidate.to_map(), method).unwrap();
            assert_eq!(restored.to_map(), original);

            let mut progress = NoopProgressTracker;
            let trainer = ClassifierTrainerFactory::create(
                restored.as_ref(),
                2,
                &TerminationFlag::default(),
                &mut progress,
                &Concurrency::single_threaded(),
                None,
                false,
                &ModelSpecificMetricsHandler::noop(),
            );
            let classifier = trainer.train(&features, &labels, &Arc::new(vec![0, 1]));
            let data = classifier
                .data()
                .as_any()
                .downcast_ref::<SVMClassifierData>()
                .unwrap();
            assert_eq!(data.models().len(), 2);
            for model in data.models() {
                match (&kernel, &model.kernel) {
                    (SVMKernelType::Linear, SVMKernelType::Linear) => {}
                    (SVMKernelType::Rbf { gamma: expected }, SVMKernelType::Rbf { gamma }) => {
                        assert_eq!(gamma, expected);
                    }
                    _ => panic!("Expected {kernel:?}, trained {:?}", model.kernel),
                }
            }
        }
    }

    #[test]
    fn svm_gamma_range_is_materialized_and_validated() {
        let method = TrainingMethod::SVMClassification;
        let input = HashMap::from([
            ("kernel".to_owned(), json!("rbf")),
            ("gamma".to_owned(), json!({"range": [1e-10, 2e-10]})),
        ]);
        let config = TunableTrainerConfig::of(&input, method).unwrap();
        let candidate = RandomSearch::new(HashMap::from([(method, vec![config])]), 1, 42)
            .next()
            .unwrap()
            .to_map();
        assert_eq!(candidate["kernel"], json!("rbf"));
        assert!((1e-10..2e-10).contains(&candidate["gamma"].as_f64().unwrap()));

        for (kernel, gamma, expected_parameter) in [
            (json!("rbf"), json!(null), "gamma"),
            (json!("rbf"), json!(0.0), "gamma"),
            (json!("rbf"), json!(-0.5), "gamma"),
            (json!("rbf"), json!({"range": [0.0, 1.0]}), "gamma"),
            (json!("linear"), json!(0.75), "gamma"),
            (json!("unknown"), json!(null), "kernel"),
        ] {
            let invalid =
                HashMap::from([("kernel".to_owned(), kernel), ("gamma".to_owned(), gamma)]);
            let error = TunableTrainerConfig::of(&invalid, method).err().unwrap();
            assert!(error.contains(expected_parameter), "{error}");
        }
    }
}
