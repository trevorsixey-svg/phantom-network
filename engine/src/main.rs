mod api;
mod detection;
mod lab;
mod model;
mod pcap;
mod state;

use std::net::SocketAddr;
use state::AppState;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let state = AppState::new();
    let app = api::router(state);
    let addr: SocketAddr = "127.0.0.1:8787".parse().expect("valid bind address");
    let listener = TcpListener::bind(addr).await.expect("bind API listener");

    tracing::info!(
        "PHANTOM NETWORK engine listening on http://{addr} (defensive lab and offline forensics)"
    );
    axum::serve(listener, app).await.expect("serve API");
}
