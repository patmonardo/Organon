//! Local, single-trust-domain HTTP host for the Kernel applications.
use gds::applications::server::ApplicationServer;
use gds::applications::services::rest;
use std::sync::Arc;
use tokio::net::TcpListener;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let port = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "8080".into())
        .parse::<u16>()?;
    let token = match std::env::var("ORGANON_APP_TOKEN") {
        Ok(token) => token,
        Err(std::env::VarError::NotPresent) => {
            let token = uuid::Uuid::new_v4().to_string();
            eprintln!("Temporary local bearer token: {token}");
            token
        }
        Err(error) => return Err(error.into()),
    };
    let server = Arc::new(ApplicationServer::new());
    #[cfg(unix)]
    let _monitor = std::env::var_os("ORGANON_TASK_SOCKET")
        .map(|path| {
            gds::applications::services::task_monitor::TaskMonitor::bind(path, server.task_daemon())
        })
        .transpose()?;
    let router = rest::router(server, &token)?;
    tokio::runtime::Runtime::new()?.block_on(async move {
        let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port)).await?;
        eprintln!(
            "Organon Application Server http://{}/v0.3",
            listener.local_addr()?
        );
        axum::serve(listener, router).await
    })?;
    Ok(())
}
