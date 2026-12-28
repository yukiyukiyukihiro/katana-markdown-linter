use super::{
    config::RemoteConfig,
    transport::{handle_mcp, RemoteHttpState},
};
use axum::{routing::any, Router};
use std::io;

pub(crate) struct KmlMcpRemoteRuntime;

impl KmlMcpRemoteRuntime {
    pub(crate) async fn run_from_env() -> Result<(), Box<dyn std::error::Error>> {
        let config = RemoteConfig::from_env().map_err(invalid_input)?;
        init_logging();

        let state = RemoteHttpState::new(
            config.auth.clone(),
            config.limits.clone(),
            config.allowed_hosts.clone(),
        );
        let app = Router::new()
            .route(&config.endpoint, any(handle_mcp))
            .with_state(state);

        let listener = tokio::net::TcpListener::bind(config.addr).await?;
        let shutdown = shutdown_signal()?;
        eprintln!(
            "kml-mcp-remote listening on http://{}{}",
            listener.local_addr()?,
            config.endpoint
        );
        axum::serve(listener, app)
            .with_graceful_shutdown(shutdown)
            .await?;
        Ok(())
    }
}

fn init_logging() {
    let filter = std::env::var("RUST_LOG").unwrap_or_else(|_| "info".to_string());
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(io::stderr)
        .try_init();
}

fn invalid_input(message: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

#[cfg(unix)]
fn shutdown_signal() -> io::Result<impl std::future::Future<Output = ()>> {
    use tokio::signal::unix::{signal, SignalKind};
    let mut stop = signal(SignalKind::terminate())?;
    Ok(async move {
        stop.recv().await;
    })
}

#[cfg(not(unix))]
fn shutdown_signal() -> io::Result<impl std::future::Future<Output = ()>> {
    Ok(async {
        let _ = tokio::signal::ctrl_c().await;
    })
}
