//! A Plan orders fit/predict pairs. One pair fits on its own observations
//! and predicts on the current Base. Only the prediction feeds the next pair.
use super::{Determination, Plan};
use crate::collections::dataset::{
    feature::Feature,
    meta_frame::{MembershipModel, MetaFrame, MetaFrameError, MetaFrameMaterialization},
    BaseFrame, Rows, Table,
};
use std::collections::{BTreeMap, BTreeSet};
use std::marker::PhantomData;

/// Image of one source predicate and every witness of its image.
#[derive(Debug, serde::Serialize)]
pub struct FunctionImage {
    pub predicate: String,
    pub values: BTreeSet<String>,
    pub preimage: BTreeSet<String>,
}

impl Plan {
    /// Establish the predicate on observations. Keep the returned MetaFrame
    /// to apply the same determination to several populations.
    pub fn fit(
        component: &dyn Determination,
        observations: &BaseFrame,
    ) -> Result<MetaFrame, MetaFrameError> {
        component.fit(observations)
    }

    /// Apply the current predicate without revising it. The prediction has
    /// its own stage record. Any earlier fit stays on the returned MetaFrame.
    pub fn predict(
        model: &MetaFrame,
        cases: &BaseFrame,
    ) -> Result<MetaFrameMaterialization, MetaFrameError> {
        model.process(cases)
    }

    /// One round. The result holds the fitted Model (including its last_fit)
    /// and the separate prediction stage. Neither input is changed.
    pub fn fit_predict(
        component: &dyn Determination,
        observations: &BaseFrame,
        cases: &BaseFrame,
    ) -> Result<MetaFrameMaterialization, MetaFrameError> {
        let fitted = Self::fit(component, observations)?;
        Self::predict(&fitted, cases)
    }

    /// Declare a finite function by its graph. The input keys are its full
    /// domain. Every input must have one non-null text output. Repeated
    /// outputs represent distinct witnesses for the same value.
    pub fn function<A, B>(
        input: &str,
        output: &str,
        observations: &BaseFrame,
    ) -> Result<FunctionPlan<A, B>, String> {
        if input == output || input == "is_member" || output == "is_member" {
            return Err(
                "Use distinct function columns and reserve `is_member` for membership".into(),
            );
        }
        let pairs = Rows::of_base("function", "graph", observations)
            .text_pairs(input, output)
            .map_err(|error| error.to_string())?;
        let mut graph = BTreeMap::new();
        for (x, y) in pairs {
            if graph.insert(x.clone(), y).is_some() {
                return Err(format!("duplicate function input `{x}` in `{input}`"));
            }
        }
        Ok(FunctionPlan {
            steps: vec![Assignment {
                input: input.into(),
                output: output.into(),
                graph,
            }],
            sorts: PhantomData,
        })
    }

    /// Interpret a projected Base as a function graph. Check the function
    /// against all supplied rows, then transport each named Boolean set.
    pub fn trace_images(
        base: &BaseFrame,
        input: &str,
        output: &str,
        predicates: &[String],
    ) -> Result<Vec<FunctionImage>, String> {
        enum Source {}
        enum Target {}
        let function = Self::function::<Source, Target>(input, output, base)?;
        let rows = Rows::of_base("image", "graph", base);
        let keys = rows.text(input).map_err(|error| error.to_string())?;
        let cases = Table::new("domain")
            .text(input, &keys)
            .build_base()
            .map_err(|error| error.to_string())?;
        let prediction = function.run(&cases)?.base();
        let values = Rows::of_base("image", "prediction", &prediction)
            .text(output)
            .map_err(|error| error.to_string())?;
        if values != rows.text(output).map_err(|error| error.to_string())? {
            return Err("function prediction differs from the observed graph".into());
        }
        let target = Table::new("range")
            .text(output, values.into_iter().collect::<BTreeSet<_>>())
            .build_base()
            .map_err(|error| error.to_string())?;
        let mut images = Vec::new();
        for predicate in predicates {
            let flags = rows.bool(predicate).map_err(|error| error.to_string())?;
            let selected = keys
                .iter()
                .zip(flags)
                .filter_map(|(x, keep)| keep.then_some(x));
            let subset = Table::new("selected")
                .text(input, selected)
                .build_base()
                .map_err(|error| error.to_string())?;
            let set = MembershipModel::fit(input, &cases, &subset)?;
            let image = function.image(&set)?;
            let preimage = function.preimage(&image)?;
            images.push(FunctionImage {
                predicate: predicate.clone(),
                values: image.predict(&target)?.node().text_keys(output)?,
                preimage: preimage.predict(&cases)?.node().text_keys(input)?,
            });
        }
        Ok(images)
    }
}

struct Assignment {
    input: String,
    output: String,
    graph: BTreeMap<String, String>,
}

impl Assignment {
    fn round(&self, cases: &BaseFrame) -> Result<MetaFrameMaterialization, String> {
        if cases.node().has_property(&self.output) {
            return Err(format!("prediction would overwrite `{}`", self.output));
        }
        let inputs = Rows::of_base("function", "cases", cases)
            .text(&self.input)
            .map_err(|error| error.to_string())?;
        if let Some(x) = inputs.iter().find(|x| !self.graph.contains_key(*x)) {
            return Err(format!("no assignment for `{x}` in `{}`", self.input));
        }
        let name = format!("{}.{}", self.input, self.output);
        let feature = Feature::lookup(&self.input, &self.output, &self.graph);
        let model = feature
            .as_model(&name, Plan::from_var("cases").named(&name))
            .map_err(|error| error.to_string())?;
        // The output values are captured by the Feature. Fit against every
        // observed key, even when the prediction scope contains only a few.
        let domain = Table::new("domain")
            .text(&self.input, self.graph.keys())
            .build_base()
            .map_err(|error| error.to_string())?;
        Plan::fit_predict(&model, &domain, cases).map_err(|error| error.to_string())
    }
}

/// A non-empty chain of typed finite functions. Each intermediate column
/// remains visible on the returned BaseFrame.
pub struct FunctionPlan<A, B> {
    steps: Vec<Assignment>,
    sorts: PhantomData<fn(A) -> B>,
}

impl<A, B> FunctionPlan<A, B> {
    /// Compose only at a shared sort and column, with an assignment for
    /// every possible intermediate value. A wider next domain is allowed.
    ///
    /// ```compile_fail
    /// use gds::collections::dataset::FunctionPlan;
    /// enum Token {}
    /// enum Word {}
    /// enum Class {}
    /// fn mixed(f: FunctionPlan<Token, Word>, g: FunctionPlan<Token, Class>) {
    ///     f.then(g);
    /// }
    /// ```
    pub fn then<C>(mut self, next: FunctionPlan<B, C>) -> Result<FunctionPlan<A, C>, String> {
        let before = self.steps.last().unwrap();
        let after = &next.steps[0];
        if before.output != after.input {
            return Err(format!(
                "expected input `{}`, got `{}`",
                before.output, after.input
            ));
        }
        if let Some(y) = before
            .graph
            .values()
            .find(|y| !after.graph.contains_key(*y))
        {
            return Err(format!(
                "no assignment for intermediate `{y}` in `{}`",
                after.input
            ));
        }
        self.steps.extend(next.steps);
        Ok(FunctionPlan {
            steps: self.steps,
            sorts: PhantomData,
        })
    }

    /// Run every round in order, retaining the fitted MetaFrames and the
    /// prediction records. A failed round never becomes the next input.
    pub fn run(&self, cases: &BaseFrame) -> Result<FunctionRun, String> {
        let mut current = cases.clone();
        let mut rounds = Vec::with_capacity(self.steps.len());
        for step in &self.steps {
            let stage = step
                .round(&current)
                .map_err(|error| format!("{} → {}: {error}", step.input, step.output))?;
            current = stage.base();
            rounds.push(stage);
        }
        Ok(FunctionRun { rounds })
    }

    fn graph(&self) -> impl Iterator<Item = (&String, &String)> {
        self.steps[0].graph.iter().map(|(x, y)| {
            let z = self.steps[1..].iter().fold(y, |v, step| &step.graph[v]);
            (x, z)
        })
    }

    /// Direct image. Equal output values collapse to one identity.
    pub fn image(&self, set: &MembershipModel<A>) -> Result<MembershipModel<B>, String> {
        let members = set.extension_on(&self.steps[0].input, self.steps[0].graph.keys())?;
        let target = self.steps.last().unwrap();
        let selected = self
            .graph()
            .filter(|(x, _)| members.contains(*x))
            .map(|(_, y)| y.clone())
            .collect();
        MembershipModel::derived(
            &target.output,
            target.graph.values().cloned().collect(),
            selected,
        )
    }

    /// Inverse image. Keep every source witness, even for a many-to-one map.
    pub fn preimage(&self, set: &MembershipModel<B>) -> Result<MembershipModel<A>, String> {
        let target = self.steps.last().unwrap();
        let values: BTreeSet<_> = target.graph.values().collect();
        let members = set.extension_on(&target.output, values.into_iter())?;
        let selected = self
            .graph()
            .filter(|(_, y)| members.contains(*y))
            .map(|(x, _)| x.clone())
            .collect();
        MembershipModel::derived(
            &self.steps[0].input,
            self.steps[0].graph.keys().cloned().collect(),
            selected,
        )
    }
}

pub struct FunctionRun {
    rounds: Vec<MetaFrameMaterialization>,
}

impl FunctionRun {
    pub fn rounds(&self) -> &[MetaFrameMaterialization] {
        &self.rounds
    }

    pub fn base(&self) -> BaseFrame {
        self.rounds.last().unwrap().base()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    enum Token {}
    enum Word {}
    enum Class {}

    fn keys(name: &str, xs: &[&str]) -> BaseFrame {
        Table::new("keys")
            .text(name, xs.iter().copied())
            .build_base()
            .unwrap()
    }

    fn spelling() -> FunctionPlan<Token, Word> {
        let graph = Table::new("spelling")
            .text("id", ["t3", "t1", "t2"])
            .text("word", ["judgment", "concept", "judgment"])
            .build_base()
            .unwrap();
        Plan::function("id", "word", &graph).unwrap()
    }

    #[test]
    fn plan_pairs_fit_with_prediction_and_retains_both_grounds() {
        let classes = Table::new("classes")
            .text("word", ["concept", "judgment"])
            .text("class", ["C", "J"])
            .build_base()
            .unwrap();
        let plan = spelling()
            .then(Plan::function::<Word, Class>("word", "class", &classes).unwrap())
            .unwrap();
        let tokens = keys("id", &["t2", "t3"]);
        let run = plan.run(&tokens).unwrap();
        let result = run.base();
        let rows = Rows::of_base("prediction", "result", &result);
        assert_eq!(rows.text("id").unwrap(), ["t2", "t3"]);
        assert_eq!(rows.text("word").unwrap(), ["judgment", "judgment"]);
        assert_eq!(rows.text("class").unwrap(), ["J", "J"]);
        assert_eq!(run.rounds().len(), 2);
        let first = &run.rounds()[0];
        let second = &run.rounds()[1];
        assert_eq!(first.meta_frame().last_fit().unwrap().rows, 3);
        assert_eq!(second.meta_frame().last_fit().unwrap().rows, 2);
        assert_eq!(first.history()[0].beginning, tokens.fingerprint());
        assert_eq!(first.history()[0].end, second.history()[0].beginning);
        assert_eq!(second.history()[0].end, result.fingerprint());
        assert_eq!(
            result.path().collect().unwrap().fingerprint(),
            result.fingerprint()
        );
        let retry = plan.run(&keys("id", &["t1"])).unwrap().base();
        assert_eq!(
            Rows::of_base("retry", "cases", &retry)
                .text("class")
                .unwrap(),
            ["C"]
        );
        assert_eq!(plan.run(&keys("id", &[])).unwrap().base().row_count(), 0);
    }

    #[test]
    fn image_can_merge_witnesses_and_preimage_restores_the_whole_fiber() {
        use crate::collections::dataset::SetOperation::*;
        let tokens = keys("id", &["t1", "t2", "t3"]);
        let words = keys("word", &["concept", "judgment"]);
        let a = MembershipModel::fit("id", &tokens, &keys("id", &["t2"])).unwrap();
        let b = MembershipModel::fit("id", &tokens, &keys("id", &["t3"])).unwrap();
        let f = spelling();
        let image_a = f.image(&a).unwrap();
        let image_b = f.image(&b).unwrap();
        let before = f.image(&a.combine(Intersection, &b).unwrap()).unwrap();
        let after = image_a.combine(Intersection, &image_b).unwrap();
        assert_eq!(before.predict(&words).unwrap().row_count(), 0);
        assert_eq!(after.predict(&words).unwrap().row_count(), 1);
        let witness = f.preimage(&image_a).unwrap().predict(&tokens).unwrap();
        assert_eq!(
            Rows::of_base("test", "witness", &witness)
                .text("id")
                .unwrap(),
            ["t2", "t3"]
        );
        let union = f.image(&a.combine(Union, &b).unwrap()).unwrap();
        assert_eq!(
            union.predict(&words).unwrap().fingerprint(),
            image_a
                .combine(Union, &image_b)
                .unwrap()
                .predict(&words)
                .unwrap()
                .fingerprint()
        );
        let smaller = keys("word", &["concept"]);
        let partial = MembershipModel::fit("word", &smaller, &smaller).unwrap();
        assert!(f.preimage(&partial).is_err());
    }

    #[test]
    fn functions_refuse_ambiguous_missing_or_incompatible_assignments() {
        for bad in [
            Table::new("dup")
                .text("id", ["a", "a"])
                .text("word", ["A", "B"])
                .build_base()
                .unwrap(),
            Table::new("null")
                .text("id", ["a"])
                .opt_text("word", vec![None])
                .build_base()
                .unwrap(),
            Table::new("number")
                .text("id", ["a"])
                .u64("word", vec![1])
                .build_base()
                .unwrap(),
        ] {
            assert!(Plan::function::<Token, Word>("id", "word", &bad).is_err());
        }
        let partial = Table::new("partial")
            .text("word", ["concept"])
            .text("class", ["C"])
            .build_base()
            .unwrap();
        assert!(spelling()
            .then(Plan::function::<Word, Class>("word", "class", &partial).unwrap())
            .is_err());
        assert!(spelling().run(&keys("id", &["unknown"])).is_err());
        assert!(spelling().run(&partial).is_err());
        let empty = Table::new("empty")
            .text("id", Vec::<String>::new())
            .text("word", Vec::<String>::new())
            .build_base()
            .unwrap();
        let plan = Plan::function::<Token, Word>("id", "word", &empty).unwrap();
        assert_eq!(plan.run(&keys("id", &[])).unwrap().base().row_count(), 0);
    }
}
