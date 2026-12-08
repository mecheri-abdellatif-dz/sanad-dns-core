//! SANAD-DNS Configuration Engine
//!
//! Handles configuration loading, validation, and hot-reloading.
//! Compatible with AdGuardHome.yaml format.

pub mod config;
pub mod loader;
pub mod validator;
pub mod watcher;

pub use config::SanadConfig;
pub use loader::ConfigLoader;
pub use validator::ConfigValidator;
pub use watcher::ConfigWatcher;
