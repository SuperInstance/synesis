//! QUIC tunnel for secure cloud communication
//!
//! This module provides a persistent, low-latency QUIC tunnel
//! with mTLS authentication and automatic reconnection.

pub mod endpoint;
pub mod heartbeat;
pub mod reconnect;
pub mod state;
pub mod tls;
#[allow(clippy::module_inception)]
pub mod tunnel;
pub mod r#types;

pub use r#types::{TunnelConfig, TunnelState, TunnelStats};
pub use tunnel::CloudTunnel;
