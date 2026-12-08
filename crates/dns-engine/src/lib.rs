//! SANAD-DNS Core DNS Engine
//!
//! The main DNS processing engine that coordinates all components.

pub mod engine;
pub mod request_handler;

pub use engine::DnsEngine;
pub use request_handler::DnsRequestHandler;
