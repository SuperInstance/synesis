//! Billing and usage tracking
//!
//! This module provides local-first billing with cloud sync.

pub mod client;
pub mod r#types;

pub use client::{BillingClient, CostCalculation};
pub use r#types::{Balance, BillingTier, LocalLedger, UsageEvent};
