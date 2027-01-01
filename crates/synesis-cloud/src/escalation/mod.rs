//! Cloud escalation client
//!
//! This module provides the client for escalating queries to cloud LLMs.

pub mod client;
pub mod context;
pub mod r#types;

pub use client::{ClientStats, EscalationClient};
pub use context::EscalationContextBuilder;
pub use r#types::{
    CloudModel, EscalationContext, EscalationRequest, EscalationResponse, KnowledgeChunk, Message,
    TokenUsage, UserPreferences,
};
