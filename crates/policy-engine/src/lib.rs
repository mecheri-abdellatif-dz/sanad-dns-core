//! SANAD-DNS Policy Engine
//!
//! Per-client filtering, parental control, and policy management.
//! Supports device groups, schedules, and custom policies.

pub mod policy;
pub mod client;
pub mod group;
pub mod schedule;

pub use policy::PolicyEngine;
pub use client::ClientProfile;
pub use group::DeviceGroup;
pub use schedule::Schedule;
