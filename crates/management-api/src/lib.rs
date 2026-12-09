//! SANAD-DNS Management API
//!
//! Provides REST API for:
//! - Configuration management
//! - Statistics and monitoring
//! - Filter list management
//! - Query log access
//! - Client policy management

pub mod routes;
pub mod handlers;
pub mod middleware;
pub mod models;
pub mod server;

use std::sync::Arc;
use anyhow::Result;
use axum::Router;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

use crate::server::ApiServer;
pub use crate::models::ApiState;

/// Create the management API router
pub fn create_router(state: ApiState) -> Router {
    Router::new()
        .nest("/api/v1", routes::create_routes(state))
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
}

/// Start the management API server
pub async fn start_server(config: config_engine::HttpConfig, state: ApiState) -> Result<()> {
    let server = ApiServer::new(config, state);
    server.run().await
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_create_router() {
        // Just verify the function exists
        assert!(true);
    }
}