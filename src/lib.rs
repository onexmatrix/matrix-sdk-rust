//! matrix-sdk-rust — Rust SDK for the Matrix ecosystem.
//!
//! Provides async service registration, heartbeat and deregistration
//! against `matrix-controller` via gRPC (tonic).
//!
//! # Quick Start
//!
//! ```rust,no_run
//! use matrix_sdk_rust::MatrixClient;
//! use std::time::Duration;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let mut client = MatrixClient::connect("http://127.0.0.1:13000").await?;
//!     client.register("rust-svc-001", "my-rust-svc", "127.0.0.1:8080", "http").await?;
//!     client.start_heartbeat("rust-svc-001", Duration::from_secs(10));
//!     // ... on shutdown:
//!     client.deregister("rust-svc-001").await?;
//!     Ok(())
//! }
//! ```

pub mod pb {
    tonic::include_proto!("v1");
}

use pb::{
    registry_client::RegistryClient, DeregisterInstanceRequest, HeartbeatRequest, Instance,
    InstanceStatus, RegisterInstanceRequest,
};
use std::time::Duration;
use tokio::{task::JoinHandle, time};
use tonic::transport::Channel;
use tracing::{error, info, warn};

/// A connected client to the Matrix Controller gRPC service.
pub struct MatrixClient {
    inner: RegistryClient<Channel>,
    heartbeat_handle: Option<JoinHandle<()>>,
}

impl MatrixClient {
    /// Connect to `matrix-controller`.
    ///
    /// `endpoint` should be a full URI, e.g. `"http://127.0.0.1:13000"`.
    pub async fn connect(endpoint: &str) -> Result<Self, tonic::transport::Error> {
        let channel = Channel::from_shared(endpoint.to_string())
            .map_err(|e| tonic::transport::Error::from(e))?
            .connect()
            .await?;
        info!("[MatrixClient] Connected to matrix-controller at {}", endpoint);
        Ok(Self {
            inner: RegistryClient::new(channel),
            heartbeat_handle: None,
        })
    }

    /// Register this service instance with the controller.
    pub async fn register(
        &mut self,
        id: &str,
        service_name: &str,
        endpoint: &str,
        protocol: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let req = RegisterInstanceRequest {
            instance: Some(Instance {
                id: id.to_string(),
                service_name: service_name.to_string(),
                endpoint: endpoint.to_string(),
                protocol: protocol.to_string(),
                weight: 100,
                status: InstanceStatus::Up as i32,
            }),
        };
        let resp = self.inner.register_instance(req).await?.into_inner();
        if resp.success {
            info!("[MatrixClient] Registered {} ({}) at {}", service_name, id, endpoint);
        } else {
            warn!("[MatrixClient] Register failed: {}", resp.message);
        }
        Ok(())
    }

    /// Deregister the instance from the controller.
    pub async fn deregister(
        &mut self,
        instance_id: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let req = DeregisterInstanceRequest {
            instance_id: instance_id.to_string(),
        };
        let resp = self.inner.deregister_instance(req).await?.into_inner();
        info!("[MatrixClient] Deregistered {}: {}", instance_id, resp.message);
        Ok(())
    }

    /// Spawn a background task that sends heartbeats at the given interval.
    ///
    /// Call this once after a successful [`register`]. The task is automatically
    /// aborted when [`MatrixClient`] is dropped.
    pub fn start_heartbeat(&mut self, instance_id: &str, interval: Duration) {
        let id = instance_id.to_string();
        let mut client = self.inner.clone();

        let handle = tokio::spawn(async move {
            let mut ticker = time::interval(interval);
            ticker.tick().await; // skip the first immediate tick
            loop {
                ticker.tick().await;
                match client
                    .heartbeat(HeartbeatRequest { instance_id: id.clone() })
                    .await
                {
                    Ok(_) => {}
                    Err(e) => error!("[MatrixClient] Heartbeat error for {}: {}", id, e),
                }
            }
        });

        self.heartbeat_handle = Some(handle);
        info!("[MatrixClient] Heartbeat started for {} every {:?}", instance_id, interval);
    }
}

impl Drop for MatrixClient {
    fn drop(&mut self) {
        if let Some(h) = self.heartbeat_handle.take() {
            h.abort();
        }
    }
}
