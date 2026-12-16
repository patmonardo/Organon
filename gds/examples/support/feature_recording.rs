//! Record the dependency prediction and check it against each actual Fit.
use super::{chain, EvalMode, MetaFrame, PlanEnv, COUNT, SECONDS};
use serde_json::{json, Value};
use std::{collections::BTreeSet, error::Error, path::Path};

pub fn write(baseline: &MetaFrame) -> Result<(), Box<dyn Error>> {
    let dependencies = baseline.dependencies();
    let names = dependencies.labels();
    let order: Vec<_> = dependencies
        .order()
        .into_iter()
        .map(|i| &names[i])
        .collect();
    let links: Vec<_> = dependencies
        .links()
        .iter()
        .map(|link| {
            json!({
                "feature": link.feature, "provider": link.provider, "column": link.column,
            })
        })
        .collect();

    let mut cases = Vec::new();
    for conflict in std::iter::once(None).chain(names.iter().map(|name| Some(name.as_str()))) {
        let predicted = conflict
            .map(|name| dependencies.downstream(name))
            .unwrap_or_default();
        let experiment = chain(conflict)?;
        assert_eq!(experiment.dependencies(), dependencies);
        let stage = experiment.materialize(&PlanEnv::new(), EvalMode::Fit)?;
        let admission = stage.admission();
        let refused: Vec<_> = admission
            .refused()
            .iter()
            .map(|r| {
                json!({
                    "feature": r.feature, "reason": r.reason.as_str(), "ground": r.ground,
                })
            })
            .collect();
        let expected: BTreeSet<_> = predicted
            .iter()
            .map(String::as_str)
            .chain(conflict)
            .collect();
        assert_eq!(
            expected,
            admission
                .refused()
                .iter()
                .map(|r| r.feature.as_str())
                .collect()
        );

        let table = stage.appearance().table();
        let mut columns = Vec::<Value>::new();
        for name in table.column_names() {
            let values: Vec<_> = table
                .get_column(&name)?
                .i64()?
                .into_no_null_iter()
                .collect();
            assert_eq!(values.len(), table.row_count());
            columns.push(json!({"name": name, "values": values}));
        }
        cases.push(json!({
            "conflict": conflict, "downstream": predicted, "admitted": admission.admitted(),
            "refusals": refused, "columns": columns,
        }));
    }
    let data = json!({
        "seed": COUNT, "conflictingMark": SECONDS, "authored": names,
        "order": order, "links": links, "cases": cases,
    });
    let folder =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/collections/dataset/metaframe");
    std::fs::create_dir_all(&folder)?;
    let path = folder.join("dataset_mf_feature_dag.json");
    std::fs::write(&path, serde_json::to_string_pretty(&data)? + "\n")?;
    println!("Recorded {}", path.display());
    Ok(())
}
