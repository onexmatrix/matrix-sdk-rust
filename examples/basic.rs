//! Basic usage example for matrix-sdk-rust.
//! Run with: cargo run --example basic

use matrix_sdk_rust::MatrixClient;
use std::time::Duration;
use tokio::signal;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse()?))
        .init();

    // 1. Connect to matrix-controller
    let mut client = MatrixClient::connect("http://127.0.0.1:13000").await?;

    // 2. Register this service
    client
        .register("rust-svc-001", "my-rust-service", "127.0.0.1:8080", "http")
        .await?;

    // 3. Start heartbeat every 10 seconds
    client.start_heartbeat("rust-svc-001", Duration::from_secs(10));

    println!("Service running. Press Ctrl+C to stop.");

    // 4. Wait for Ctrl+C / SIGTERM
    signal::ctrl_c().await?;

    // 5. Deregister on shutdown
    client.deregister("rust-svc-001").await?;
    println!("Deregistered. Bye!");

    Ok(())
}
