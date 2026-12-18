//! A bounded RustScript study for Doctrine. Only the investigator's settings
//! and token occurrences cross the wire. Plan owns the comparisons.
use super::{model_review, spec, OUTPUT};
use crate::collections::dataframe::{
    col, lit,
    pl::{df, DataType, NULL},
    when, GDSDataFrame,
};
use crate::collections::dataset::{
    core::{DatasetOrb, FrameObject},
    feature::Feature,
    meta_frame::MetaFrame,
    model::{MeaningSchema, ModelView},
    plan::{ExperimentalDesign, FactorialDesign, JudgmentInput, Plan, PlanEnv},
    Dataset,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::HashSet, sync::Arc};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum Setting {
    Off,
    On,
    Vary,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    lowercase: Setting,
    strip_period: Setting,
    trim: Setting,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Token {
    token: String,
    spelling: String,
    expected: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Study {
    rules: Rules,
    test: String,
    tokens: Vec<Token>,
}

pub(crate) struct Prepared {
    pub(super) review: Value,
    model: MetaFrame,
    design: FactorialDesign,
    study: Study,
}

fn source(tokens: &[Token]) -> Result<GDSDataFrame> {
    let column =
        |field: fn(&Token) -> &String| tokens.iter().map(|t| field(t).as_str()).collect::<Vec<_>>();
    Ok(GDSDataFrame::new(df!(
        "token" => column(|t| &t.token),
        "spelling" => column(|t| &t.spelling),
        "expected" => column(|t| &t.expected)
    )?))
}

impl Study {
    pub(super) fn prepare(self) -> Result<Prepared> {
        if !(1..=24).contains(&self.tokens.len()) {
            return Err("Supply 1–24 token occurrences.".into());
        }
        let mut ids = HashSet::new();
        for t in &self.tokens {
            if t.token.trim() != t.token
                || !ids.insert(&t.token)
                || [&t.token, &t.spelling, &t.expected]
                    .iter()
                    .any(|s| s.trim().is_empty() || s.encode_utf16().count() > 64)
            {
                return Err(
                    "Use unique, trimmed token IDs and nonempty fields of at most 64 characters."
                        .into(),
                );
            }
        }
        let form = MeaningSchema::new()
            .flag("lowercase")
            .flag("strip_period")
            .flag("trim")
            .flag("correct");
        let mut design = ExperimentalDesign::factorial("token", ("correct", DataType::Boolean))
            .hold("spelling", DataType::String)
            .hold("expected", DataType::String)
            .test_invariance(&self.test);
        let rules = [
            ("lowercase", self.rules.lowercase),
            ("strip_period", self.rules.strip_period),
            ("trim", self.rules.trim),
        ];
        for (name, setting) in rules {
            if matches!(setting, Setting::Vary) {
                design = design.factor(name, [false, true]);
            }
        }
        let matrix = design.matrix(&form)?;
        let switch = |name: &str, setting| match setting {
            Setting::Vary => col(name),
            Setting::On => lit(true),
            Setting::Off => lit(false),
        };
        let features = [
            (
                "trimmed",
                when(switch("trim", self.rules.trim))
                    .then(col("spelling").str().strip_chars(lit(NULL)))
                    .otherwise(col("spelling")),
            ),
            (
                "cased",
                when(switch("lowercase", self.rules.lowercase))
                    .then(col("trimmed").str().to_lowercase())
                    .otherwise(col("trimmed")),
            ),
            (
                "candidate",
                when(switch("strip_period", self.rules.strip_period))
                    .then(col("cased").str().strip_suffix(lit(".")))
                    .otherwise(col("cased")),
            ),
            ("correct", col("candidate").eq(col("expected"))),
        ]
        .into_iter()
        .map(|(name, expr)| JudgmentInput::contingent(Feature::additive(name, expr)))
        .collect();
        let model = MetaFrame::build(
            spec("token-recognition", ModelView::Tokens),
            None,
            features,
            Plan::from_var("tokens"),
        )?
        .with_schema(form);

        // Infer all output schemas on a typed, empty source. Only the task
        // binds the supplied occurrences and collects responses.
        let env = PlanEnv::new().bind_dataset("tokens", Dataset::new(source(&[])?));
        let prepared = model.factorial(design.clone(), &env)?;
        let mut review = model_review(&prepared.trials()[0], Value::Null);
        let mut trials = Vec::new();
        for (index, trial) in prepared.review().iter().enumerate() {
            let mut settings = json!({});
            for (name, setting) in rules {
                settings[name] = match setting {
                    Setting::Off => json!(false),
                    Setting::On => json!(true),
                    Setting::Vary => json!(matrix.dataframe().get_column(name)?.bool()?.get(index)),
                };
            }
            trials.push(json!({"settings":settings,"admitted":trial.admission.admitted()}));
        }
        review["experiment"] = json!({"study":self, "trials":trials,
            "unit":design.unit,"response":design.response,"controls":design.controls.iter().map(|(name,_)| name).collect::<Vec<_>>()});
        Ok(Prepared {
            review,
            model,
            design,
            study: self,
        })
    }
}

impl Prepared {
    pub(super) fn run(&self, world: &mut Option<DatasetOrb>) -> Result<Value> {
        let table = source(&self.study.tokens)?;
        let env = PlanEnv::new().bind_dataset("tokens", Dataset::new(table.clone()));
        let mut result = self.model.factorial(self.design.clone(), &env)?.run()?;
        let evidence = result.evidence?;
        let effects = evidence
            .effects()?
            .into_iter()
            .map(|e| json!({"factors":e.factors,"estimate":e.estimate}))
            .collect::<Vec<_>>();
        let judgment = &evidence.judgments()[0];
        let pairs = judgment.comparisons.dataframe().dataframe();
        let mut comparisons = Vec::new();
        for i in 0..pairs.height() {
            comparisons.push(json!({
                "token":pairs.column("unit")?.str()?.get(i),
                "from":pairs.column("baseline_trial")?.u64()?.get(i),
                "to":pairs.column("variant_trial")?.u64()?.get(i),
                "changed":pairs.column("changed")?.bool()?.get(i)
            }));
        }
        let mut observations = Vec::new();
        for trial in &result.trials {
            let data = trial.appearance().table().dataframe();
            let mut rows = Vec::new();
            for i in 0..data.height() {
                rows.push(json!({"token":data.column("token")?.str()?.get(i),
                    "candidate":data.column("candidate")?.str()?.get(i),
                    "correct":data.column("correct")?.bool()?.get(i)}));
            }
            observations.push(rows);
        }
        // Shell exposes one stage for a subsequent GQL call. The last row
        // of the complete crossing has every varied rule switched on.
        let published = result.trials.len() - 1;
        let stage = result.trials.pop().ok_or("missing factorial stage")?;
        let receipt = json!({"analysis":OUTPUT,"artifactIds":[OUTPUT],"frame":"MetaFrame","input":null,
            "rowCount":table.row_count(),"facts":{"mode":"Fit","admitted":stage.admission().admitted().len(),"refused":stage.admission().refused().len()},
            "experiment":{"study":self.study,"publishedTrial":published,"observations":observations,
                "effects":effects,"factor":judgment.factor,"verdict":format!("{:?}",judgment.verdict),"comparisons":comparisons}});
        world
            .get_or_insert_with(|| DatasetOrb::named("tokens", table))
            .insert_frame(OUTPUT, FrameObject::Meta(Arc::new(stage)))?;
        Ok(receipt)
    }
}
