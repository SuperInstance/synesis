//! Protocol message definitions
//!
//! This module defines the wire protocol for QUIC tunnel communication.

pub mod frame;
pub mod messages;

pub use frame::{Frame, FrameType};
pub use messages::{
    ErrorData, EscalationContextData, EscalationRequestData, EscalationResponseData,
    HeartbeatAckData, HeartbeatData, KnowledgeChunkData, MessageData, PrewarmSignalData,
    StreamChunkData, StreamEndData, TokenUsageData, TunnelMessage, UserPreferencesData,
};
