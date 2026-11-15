//! The Feature dependency DAG: the doing, as an order.
//!
//! A Feature adds columns, and its expression reads columns. When it reads one that
//! another Feature adds, it is *below* that Feature: it needs it first. Those
//! dependencies form a [`Dag`] over the Features (an edge `feature -> provider`, the
//! same shape as the Model's type hierarchy, roots first), and three things follow
//! from it:
//!
//! - **An order.** Features run in topological order, so authoring order no longer
//!   matters: a Feature written before the one it reads still runs after it. Ties keep
//!   the authored order, so a set of independent Features runs as written.
//! - **A cycle is an error** at admission, not a Polars schema failure at run time:
//!   Features that read each other's columns have no order.
//! - **Refusal propagates.** A Feature whose provider was refused (and whose column
//!   is therefore absent) is not run; it is refused for that reason, with the chain
//!   of its grounds, not for an obscure missing column.
//!
//! Columns the source frame has are not dependencies: only columns that some Feature
//! adds are. The DAG is a DataFrame ([`FeatureDependencies::frame`]), and the closure
//! table answers *impact* ([`FeatureDependencies::downstream`]: what is lost if this
//! Feature is refused).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use super::plan::Plan;
use super::prep::MarkedFeature;
use super::prep::ModelEssence;
use crate::collections::dataframe::GDSDataFrame;
use crate::collections::dataset::core::dag::{Dag, DagError, DagFrameError};
use crate::collections::dataset::model::appropriateness::{EdgeTyping, MeaningSchema};

impl Plan {
    pub(crate) fn feature_dependencies(
        &self,
        essence: &ModelEssence,
    ) -> Result<FeatureDependencies, DependencyCycle> {
        FeatureDependencies::of(&essence.features)
    }

    pub(crate) fn typed_dependencies(
        &self,
        essence: &ModelEssence,
        dependencies: &FeatureDependencies,
        schema: Option<&MeaningSchema>,
    ) -> Vec<TypedLink> {
        match schema {
            Some(schema) => dependencies.typed(&essence.features, schema),
            None => dependencies
                .links()
                .iter()
                .map(|link| TypedLink {
                    link: link.clone(),
                    typing: EdgeTyping::Untyped,
                })
                .collect(),
        }
    }

    pub(crate) fn feature_anchors(&self, essence: &ModelEssence) -> Vec<String> {
        essence
            .features
            .iter()
            .enumerate()
            .map(|(index, marked)| {
                marked
                    .feature
                    .name()
                    .map(str::to_string)
                    .unwrap_or_else(|| format!("feature-{index}"))
            })
            .collect()
    }
}

/// A Feature's label: its name, or `feature-<index>` if it has none. If two Features
/// share a name, each is `name#index`, so labels are always unique.
pub fn feature_labels(features: &[MarkedFeature]) -> Vec<String> {
    let names: Vec<Option<&str>> = features
        .iter()
        .map(|marked| marked.feature.name())
        .collect();
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for name in names.iter().flatten() {
        *seen.entry(name).or_default() += 1;
    }
    names
        .iter()
        .enumerate()
        .map(|(index, name)| match name {
            None => format!("feature-{index}"),
            Some(name) if seen[name] > 1 => format!("{name}#{index}"),
            Some(name) => (*name).to_string(),
        })
        .collect()
}

/// Features that read each other's columns in a ring.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DependencyCycle {
    /// The Features on the cycle, first repeated at the end: `[a, b, a]`.
    pub path: Vec<String>,
}

impl fmt::Display for DependencyCycle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Features depend on each other in a cycle: {}",
            self.path.join(" -> ")
        )
    }
}

impl std::error::Error for DependencyCycle {}

/// One dependency: `feature` reads `column`, which `provider` adds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DependencyLink {
    pub feature: String,
    pub provider: String,
    pub column: String,
}

/// A dependency and how the Model's Form types it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedLink {
    pub link: DependencyLink,
    pub typing: EdgeTyping,
}

/// The dependencies among a set of Features, and the order they imply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureDependencies {
    labels: Vec<String>,
    links: Vec<DependencyLink>,
    dag: Dag<String>,
}

impl FeatureDependencies {
    /// The dependencies among `features`, by the columns each adds and reads.
    pub fn of(features: &[MarkedFeature]) -> Result<Self, DependencyCycle> {
        let labels = feature_labels(features);
        let mut providers: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (index, marked) in features.iter().enumerate() {
            for column in marked.feature.added_columns() {
                providers.entry(column).or_default().push(index);
            }
        }
        let mut dag = Dag::new();
        let mut links = Vec::new();
        for (index, marked) in features.iter().enumerate() {
            dag.add_node(labels[index].clone());
            for column in marked.feature.read_columns() {
                for &provider in providers.get(&column).into_iter().flatten() {
                    if provider == index {
                        continue;
                    }
                    let link = DependencyLink {
                        feature: labels[index].clone(),
                        provider: labels[provider].clone(),
                        column: column.clone(),
                    };
                    match dag.add_edge(link.feature.clone(), link.provider.clone()) {
                        Ok(()) => {}
                        Err(DagError::Cycle(path)) => return Err(DependencyCycle { path }),
                        Err(DagError::SelfLoop(feature)) => {
                            return Err(DependencyCycle {
                                path: vec![feature.clone(), feature],
                            })
                        }
                    }
                    links.push(link);
                }
            }
        }
        Ok(Self { labels, links, dag })
    }

    /// Each Feature's label, in authored order.
    pub fn labels(&self) -> &[String] {
        &self.labels
    }

    /// The Features, as a DAG with an edge `feature -> provider` for each dependency.
    pub fn dag(&self) -> &Dag<String> {
        &self.dag
    }

    /// Every dependency, with the column that makes it one.
    pub fn links(&self) -> &[DependencyLink] {
        &self.links
    }

    /// What `feature` (by authored index) reads that some Feature provides: each
    /// provider's index and the column.
    pub fn providers_of(&self, feature: usize) -> Vec<(usize, &str)> {
        let label = &self.labels[feature];
        self.links
            .iter()
            .filter(|link| &link.feature == label)
            .filter_map(|link| {
                self.labels
                    .iter()
                    .position(|candidate| candidate == &link.provider)
                    .map(|provider| (provider, link.column.as_str()))
            })
            .collect()
    }

    /// Whether the authored order already satisfies every dependency.
    pub fn is_authored_order(&self) -> bool {
        self.order() == (0..self.labels.len()).collect::<Vec<_>>()
    }

    /// The layers of Features (authored indexes): layer 0 reads nothing another Feature
    /// provides, and a Feature is one layer past the deepest layer it reads from. Within a
    /// layer the authored order is kept; Features in one layer are independent, so they
    /// could run together.
    pub fn layers(&self) -> Vec<Vec<usize>> {
        let index: BTreeMap<&String, usize> = self
            .labels
            .iter()
            .enumerate()
            .map(|(at, label)| (label, at))
            .collect();
        self.dag
            .layers()
            .into_iter()
            .map(|layer| {
                let mut members: Vec<usize> = layer.iter().map(|label| index[label]).collect();
                members.sort_unstable();
                members
            })
            .collect()
    }

    /// The order to execute in (authored indexes): providers before readers, and the
    /// authored order wherever the dependencies leave a choice. At each step the earliest
    /// written Feature whose providers have all run goes next, so a Feature moves only as
    /// far as it must to follow what it reads.
    pub fn order(&self) -> Vec<usize> {
        let rank: BTreeMap<String, usize> = self
            .labels
            .iter()
            .enumerate()
            .map(|(at, label)| (label.clone(), at))
            .collect();
        self.dag
            .order_by(&rank)
            .into_iter()
            .map(|label| rank[&label])
            .collect()
    }

    /// Each dependency typed by the Model's Form: the provider's mark is its promise about
    /// the column, the reader's its requirement; see [`MeaningSchema::type_edge`].
    pub fn typed(&self, features: &[MarkedFeature], schema: &MeaningSchema) -> Vec<TypedLink> {
        self.links
            .iter()
            .filter_map(|link| {
                let reader = self.labels.iter().position(|l| l == &link.feature)?;
                let provider = self.labels.iter().position(|l| l == &link.provider)?;
                let typing = schema.type_edge(
                    &link.column,
                    features[provider].mark.as_ref(),
                    features[reader].mark.as_ref(),
                );
                Some(TypedLink {
                    link: link.clone(),
                    typing,
                })
            })
            .collect()
    }

    /// Every Feature `feature` needs, directly or not, by label.
    pub fn upstream(&self, feature: &str) -> BTreeSet<String> {
        self.dag.ancestors(&feature.to_string())
    }

    /// Every Feature that needs `feature`, directly or not: what is lost if it is refused.
    pub fn downstream(&self, feature: &str) -> BTreeSet<String> {
        self.dag.descendants(&feature.to_string())
    }

    /// The dependencies as a table: `(node, above)` rows, a Feature and a Feature it
    /// needs, and `(feature, null)` for one that needs none.
    pub fn frame(&self) -> Result<GDSDataFrame, DagFrameError> {
        self.dag.to_frame()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::{col, lit};
    use crate::collections::dataset::feature::Feature;
    use crate::collections::dataset::model::{ModelId, ModelKind, ModelSpec, ModelView};
    use crate::collections::dataset::plan::prep::{prepare_model, FeatureMark};
    use crate::collections::dataset::plan::PlanSource;

    fn spec() -> ModelSpec {
        ModelSpec {
            id: ModelId("test".to_string()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Features,
            output: ModelView::Features,
            description: None,
        }
    }

    fn adds(name: &str, expr: crate::collections::dataframe::GDSExpr) -> FeatureMark {
        FeatureMark::contingent(Feature::additive(name,
            expr,
        ))
    }

    fn features(marks: Vec<FeatureMark>) -> Vec<MarkedFeature> {
        prepare_model(spec(), None, marks)
            .expect("prepared")
            .features
    }

    #[test]
    fn a_feature_that_reads_what_another_adds_depends_on_it() {
        let set = features(vec![
            adds("double", col("value") * lit(2_i64)),
            adds("quad", col("double") * lit(2_i64)),
            adds("plus", col("value") + lit(1_i64)),
        ]);

        let deps = FeatureDependencies::of(&set).expect("acyclic");

        // quad reads `double`, which double adds. `value` is the source's: not a dependency.
        assert_eq!(
            deps.links(),
            [DependencyLink {
                feature: "quad".into(),
                provider: "double".into(),
                column: "double".into()
            }]
        );
        assert_eq!(deps.providers_of(1), [(0, "double")]);
        assert!(deps.providers_of(0).is_empty());
        assert_eq!(deps.layers(), [vec![0, 2], vec![1]]);
    }

    #[test]
    fn the_order_puts_providers_first_and_keeps_authored_order_otherwise() {
        // Authored backwards: quad before double.
        let set = features(vec![
            adds("quad", col("double") * lit(2_i64)),
            adds("plus", col("value") + lit(1_i64)),
            adds("double", col("value") * lit(2_i64)),
        ]);

        let deps = FeatureDependencies::of(&set).expect("acyclic");

        assert_eq!(deps.order(), [1, 2, 0], "plus and double, then quad");
        assert!(!deps.is_authored_order());
        // Independent Features run as written.
        let independent = features(vec![
            adds("a", col("value") + lit(1_i64)),
            adds("b", col("value") + lit(2_i64)),
        ]);
        assert!(FeatureDependencies::of(&independent)
            .unwrap()
            .is_authored_order());
    }

    #[test]
    fn a_cycle_among_features_is_refused_with_its_path() {
        let set = features(vec![
            adds("a", col("b") + lit(1_i64)),
            adds("b", col("c") + lit(1_i64)),
            adds("c", col("a") + lit(1_i64)),
        ]);

        let error = FeatureDependencies::of(&set).expect_err("a, b and c read each other");

        assert_eq!(error.path.first(), error.path.last());
        for feature in ["a", "b", "c"] {
            assert!(error.path.contains(&feature.to_string()), "{feature}");
        }
        assert!(error.to_string().contains("->"));
    }

    #[test]
    fn upstream_and_downstream_are_the_closure_of_the_dependencies() {
        let set = features(vec![
            adds("base", col("value") + lit(1_i64)),
            adds("mid", col("base") + lit(1_i64)),
            adds("top", col("mid") + col("base")),
            adds("other", col("value") + lit(9_i64)),
        ]);
        let deps = FeatureDependencies::of(&set).unwrap();

        assert_eq!(
            deps.downstream("base"),
            BTreeSet::from(["mid".to_string(), "top".to_string()])
        );
        assert_eq!(
            deps.upstream("top"),
            BTreeSet::from(["base".to_string(), "mid".to_string()])
        );
        assert!(deps.downstream("other").is_empty());
        // The impact of refusing `base`, as a table the closure answers.
        let frame = deps.frame().unwrap();
        assert_eq!(frame.shape(), (5, 2));
    }

    #[test]
    fn two_features_with_one_name_get_distinct_labels() {
        let set = features(vec![
            adds("x", col("value") + lit(1_i64)),
            adds("x", col("value") + lit(2_i64)),
            FeatureMark::contingent(Feature::new(crate::collections::dataset::plan::Plan::new(
                PlanSource::Var("ds".to_string()),
            ))),
        ]);

        assert_eq!(feature_labels(&set), ["x#0", "x#1", "feature-2"]);
    }
}
