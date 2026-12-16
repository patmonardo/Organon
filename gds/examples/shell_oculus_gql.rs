//! Query the contact GraphStore through the Form Application.
//! Run with `bash gds/Doctrine/workbench.sh run gql`.
#[path = "support/shell_guide.rs"]
mod shell_guide;

use gds::applications::services::ApplicationServer;
use serde_json::{json, Value};
use std::{error::Error, fs, path::Path};

fn main() -> Result<(), Box<dyn Error>> {
    let guide = shell_guide::guides()?
        .into_iter()
        .find(|g| g.id == "gql")
        .ok_or("missing GQL guide")?;
    let plan = guide.plan()?;
    let [call] = plan.calls() else {
        return Err("expected one query".into());
    };
    println!(
        "{}\n{}\n{}",
        guide.title, guide.input, guide.calls[0].purpose
    );
    let server = ApplicationServer::new();
    let invoke = |facade: &str, op: &str, mut request: Value| -> Result<Value, String> {
        request["facade"] = json!(facade);
        request["op"] = json!(op);
        request["user"] = json!({"username":"workbench"});
        request["databaseId"] = json!("algorithm-sample");
        request["graphName"] = json!("contact-referrals");
        let mut response = server.dispatch(&request);
        if response["ok"] != true {
            return Err(response.to_string());
        }
        Ok(response["data"].take())
    };
    let links: Vec<_> = [(0, 1), (1, 2), (2, 0), (3, 0), (4, 0)]
        .into_iter()
        .map(|(source, target)| json!({"source": source, "target": target, "type": "REFERS_TO"}))
        .collect();
    let snapshot = json!({"nodes":[0,1,2,3,4],"relationships":links});
    invoke("graph_store", "put", json!({"snapshot":snapshot}))?;
    let name = call.component().name();
    let request = json!({
        "program":{"morph":{"patterns":[format!("shell.{name}"), "form.return"]}},
        "opInputs":{(name):call.config()},
    });
    let preview = invoke("form_eval", "preview", request.clone())?;
    assert!(server.task_daemon().jobs().is_empty());
    println!("{}\n{}", call.config()["query"], preview["task"]["gdsl"]);
    let result = invoke("form_eval", "evaluate", request)?;
    let form = &result["proof"]["programForm"];
    let job = &form["task_job_receipt"];
    if job["succeeded"] != true {
        return Err(job.to_string().into());
    }
    let receipt = &job["pipelineOutputs"][0]["rows"];
    println!("{}\n{}", receipt["result"], guide.output);
    assert_eq!(receipt["judgment"], "admitted");
    let mut ids: Vec<String> = serde_json::from_value(receipt["result"]["values"].clone())?;
    ids.sort();
    assert_eq!(ids, ["0", "0", "0", "1", "2"]);
    if std::env::args().any(|arg| arg == "--record") {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures/collections/shell/shell_oculus_gql.json");
        let evidence = json!({"snapshot":snapshot,"query":call.config()["query"],"preview":preview,"receipt":receipt});
        fs::write(path, serde_json::to_string_pretty(&evidence)? + "\n")?;
    }
    Ok(())
}
