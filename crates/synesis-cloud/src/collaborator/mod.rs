//! Collaborator system
//!
//! This module provides invite, guest sessions, and project handover functionality.

pub mod client;
pub mod r#types;

pub use client::CollaboratorClient;
pub use r#types::{
    CollaboratorRole, GuestSession, Handover, HandoverRequest, HandoverState, Invite, InviteRequest,
};
