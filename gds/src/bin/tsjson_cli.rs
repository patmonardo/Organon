fn main() {
    use std::io::{BufRead, Read, Write};

    // Session mode: one JSON request per input line, one response per output
    // line, all in this process, so the in-memory catalog lives for the whole
    // conversation. This is how a client holds a kernel session.
    if std::env::args().nth(1).as_deref() == Some("--session") {
        let daemon = gds::task::TaskDaemon::new();
        #[cfg(unix)]
        let _monitor = std::env::var_os("ORGANON_TASK_SOCKET")
            .map(|path| gds::applications::services::task_monitor::TaskMonitor::bind(path, &daemon))
            .transpose()
            .expect("failed to open ORGANON_TASK_SOCKET");
        let stdout = std::io::stdout();
        let mut out = stdout.lock();
        for line in std::io::stdin().lock().lines() {
            let line = line.expect("failed to read stdin");
            if line.trim().is_empty() {
                continue;
            }
            let response = gds::applications::services::tsjson::invoke_with_daemon(line, &daemon);
            writeln!(out, "{response}").expect("failed to write stdout");
            out.flush().expect("failed to flush stdout");
        }
        return;
    }

    // Accept JSON request from:
    // 1) first CLI arg, else
    // 2) stdin
    let request_json = std::env::args().nth(1).unwrap_or_else(|| {
        let mut buf = String::new();
        std::io::stdin()
            .read_to_string(&mut buf)
            .expect("failed to read stdin");
        buf
    });

    // Convenience: support batching multiple requests in one process.
    //
    // If the input is a JSON array, we invoke each element in order and return a JSON array
    // of response envelopes. This is useful for examples where state is stored in-process
    // (e.g. the TSJSON in-memory catalog).
    let trimmed = request_json.trim();
    if trimmed.starts_with('[') {
        let parsed: serde_json::Value =
            serde_json::from_str(trimmed).expect("invalid JSON array input");
        let Some(arr) = parsed.as_array() else {
            panic!("expected a JSON array input");
        };

        let daemon = gds::task::TaskDaemon::new();
        let mut responses: Vec<serde_json::Value> = Vec::with_capacity(arr.len());
        for req in arr {
            let resp_json =
                gds::applications::services::tsjson::invoke_with_daemon(req.to_string(), &daemon);
            let resp: serde_json::Value =
                serde_json::from_str(&resp_json).expect("invalid JSON response");
            responses.push(resp);
        }
        print!("{}", serde_json::Value::Array(responses));
        return;
    }

    let response_json = gds::applications::services::tsjson::invoke(request_json);
    print!("{response_json}");
}
