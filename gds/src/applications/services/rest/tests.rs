use super::*;
use crate::applications::services::tsjson;
use reqwest::blocking::Client;
use std::time::Duration;

// Exercise real HTTP on a temporary loopback port. The runtime owns the
// listener and shuts it down when the test ends.
fn serve(server: Arc<ApplicationServer>) -> (tokio::runtime::Runtime, String) {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap();
    let addr = runtime.block_on(async {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let app = router(server, "test-client").unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        addr
    });
    (runtime, format!("http://{addr}/v0.3"))
}

fn client() -> Client {
    Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(15))
        .build()
        .unwrap()
}

#[test]
fn rest_and_tsjson_share_three_applications_and_the_job_table() {
    let server = Arc::new(ApplicationServer::new());
    let (_runtime, url) = serve(server.clone());
    let http = client();
    let invoke = |request: Value| -> Value {
        serde_json::from_str(&tsjson::invoke_on(&request.to_string(), &server)).unwrap()
    };
    let post = |path: &str, body: &Value| -> Value {
        let response = http
            .post(format!("{url}/{path}"))
            .bearer_auth("test-client")
            .header("content-type", "application/json")
            .body(body.to_string())
            .send()
            .unwrap();
        let status = response.status();
        let value: Value = serde_json::from_str(&response.text().unwrap()).unwrap();
        assert_eq!(status, StatusCode::OK, "{value}");
        assert_eq!(value["ok"], true, "{value}");
        value
    };
    let caller = json!({"user":{"username":"rest-test"}, "databaseId":"rest-db"});
    let mut graph = caller.clone();
    graph["graphName"] = json!("referrals");
    let mut seed = graph.clone();
    seed["snapshot"] = json!({
        "nodes":[0,1,2],
        "relationships":[
            {"source":0, "target":1, "type":"REFERS_TO"},
            {"source":1, "target":2, "type":"REFERS_TO"}
        ]
    });
    let created = post("collections/graphPut", &seed);
    assert_eq!(created["data"]["nodeCount"], 3);
    assert_eq!(post("graph_store/put", &seed)["data"], created["data"]);
    let mut language = caller.clone();
    language["program"] = json!({"text":"café"});
    for (service, op, mut params) in [
        ("collections", "language.tokenize", language),
        ("graph_store_catalog", "graphExists", graph.clone()),
        ("form_eval", "graphExists", graph.clone()),
        ("collections", "streamRelationships", graph.clone()),
        ("algorithms", "list", caller.clone()),
        ("collections", "datasetListCatalog", caller.clone()),
    ] {
        let response = post(&format!("{service}/{op}"), &params);
        params["facade"] = json!(service);
        params["op"] = json!(op);
        assert_eq!(response, invoke(params));
    }
    let mut direct = graph.clone();
    direct["mode"] = json!("stream");
    post("algorithms/pagerank", &direct);
    graph["program"] = json!({"morph":{"patterns":["algo.pagerank", "form.return"]}});
    let preview = post("form_eval/preview", &graph);
    assert!(server.task_daemon().jobs().is_empty());
    graph["facade"] = json!("form_eval");
    graph["op"] = json!("evaluate");
    let evaluated = invoke(graph);
    assert_eq!(evaluated["ok"], true, "{evaluated}");
    let response = http
        .get(format!("{url}/task.snapshot"))
        .bearer_auth("test-client")
        .send()
        .unwrap();
    let snapshot: Value = serde_json::from_str(&response.text().unwrap()).unwrap();
    let jobs = snapshot["data"]["jobs"].as_array().unwrap();
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0]["state"], "succeeded");
    assert_eq!(jobs[0]["gdsl"], preview["data"]["task"]["gdsl"]);
    assert_eq!(
        jobs[0]["id"],
        evaluated["data"]["proof"]["programForm"]["task_job_receipt"]["jobId"]
    );
}

#[test]
fn http_rejects_unauthorized_invalid_or_conflicting_requests() {
    let server = Arc::new(ApplicationServer::new());
    assert!(router(server.clone(), "").is_err());
    let (_runtime, url) = serve(server);
    let http = client();
    for (token, path, body, status, code) in [
        ("wrong", "algorithms/list", "{}", 401, "UNAUTHORIZED"),
        ("test-client", "algorithms/list", "{", 400, "INVALID_JSON"),
        (
            "test-client",
            "algorithms/list",
            "[]",
            400,
            "INVALID_REQUEST",
        ),
        (
            "test-client",
            "form_eval/preview",
            r#"{"op":"evaluate"}"#,
            400,
            "INVALID_REQUEST",
        ),
        (
            "test-client",
            "form_eval/preview",
            r#"{"facade":"algorithms"}"#,
            400,
            "INVALID_REQUEST",
        ),
        (
            "test-client",
            "unknown/ping",
            "{}",
            404,
            "UNSUPPORTED_FACADE",
        ),
        (
            "test-client",
            "algorithms/list",
            "{}",
            400,
            "INVALID_REQUEST",
        ),
    ] {
        let response = http
            .post(format!("{url}/{path}"))
            .bearer_auth(token)
            .header("content-type", "application/json")
            .body(body)
            .send()
            .unwrap();
        assert_eq!(response.status().as_u16(), status);
        let error: Value = serde_json::from_str(&response.text().unwrap()).unwrap();
        assert_eq!(error["error"]["code"], code, "{error}");
    }
}
