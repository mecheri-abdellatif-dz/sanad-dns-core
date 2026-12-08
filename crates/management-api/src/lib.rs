//! SANAD-DNS Management REST API
//!
//! Axum-based REST API for managing SANAD-DNS.
//! Compatible with AdGuard Home API endpoints.

pub mod api;
pub mod routes;
pub mod auth;
pub mod middleware;

pub use api::ManagementApi;
pub use auth::AuthMiddleware;
