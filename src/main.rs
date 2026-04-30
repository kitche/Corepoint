use std::{collections::HashMap, net::SocketAddr, sync::Arc};

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use tracing::info;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Site {
    id: Uuid,
    domain: String,
    upstream: String,
    tls_email: Option<String>,
    enabled: bool,
}

#[derive(Debug, Deserialize)]
struct CreateSiteRequest {
    domain: String,
    upstream: String,
    tls_email: Option<String>,
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    status: &'static str,
    service: &'static str,
}

#[derive(Clone, Default)]
struct AppState {
    sites: Arc<RwLock<HashMap<Uuid, Site>>>,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            std::env::var("RUST_LOG")
                .unwrap_or_else(|_| "corepoint_backend=debug,tower_http=debug,info".to_owned()),
        )
        .init();

    let state = AppState::default();

    let app = Router::new()
        .route("/health", get(health))
        .route("/api/sites", get(list_sites).post(create_site))
        .route("/api/sites/:id", get(get_site))
        .route("/api/sites/:id/enable", post(enable_site))
        .route("/api/sites/:id/disable", post(disable_site))
        .with_state(state);

    let bind_addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".to_string());
    let addr: SocketAddr = bind_addr
        .parse()
        .expect("BIND_ADDR must be a valid socket address, e.g. 127.0.0.1:3000");

    info!(%addr, "corepoint backend listening");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind listener");

    axum::serve(listener, app)
        .await
        .expect("server encountered a fatal error");
}

async fn health() -> impl IntoResponse {
    Json(HealthResponse {
        status: "ok",
        service: "corepoint-backend",
    })
}

async fn list_sites(State(state): State<AppState>) -> impl IntoResponse {
    let sites = state.sites.read().await;
    let sites = sites.values().cloned().collect::<Vec<_>>();
    Json(sites)
}

async fn get_site(Path(id): Path<Uuid>, State(state): State<AppState>) -> impl IntoResponse {
    let sites = state.sites.read().await;

    match sites.get(&id) {
        Some(site) => (StatusCode::OK, Json(site.clone())).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn create_site(
    State(state): State<AppState>,
    Json(payload): Json<CreateSiteRequest>,
) -> impl IntoResponse {
    if payload.domain.trim().is_empty() || payload.upstream.trim().is_empty() {
        return (StatusCode::BAD_REQUEST, "domain and upstream are required").into_response();
    }

    let site = Site {
        id: Uuid::new_v4(),
        domain: payload.domain,
        upstream: payload.upstream,
        tls_email: payload.tls_email,
        enabled: true,
    };

    state.sites.write().await.insert(site.id, site.clone());

    (StatusCode::CREATED, Json(site)).into_response()
}

async fn enable_site(Path(id): Path<Uuid>, State(state): State<AppState>) -> impl IntoResponse {
    set_site_enabled(state, id, true).await
}

async fn disable_site(Path(id): Path<Uuid>, State(state): State<AppState>) -> impl IntoResponse {
    set_site_enabled(state, id, false).await
}

async fn set_site_enabled(state: AppState, id: Uuid, enabled: bool) -> impl IntoResponse {
    let mut sites = state.sites.write().await;

    match sites.get_mut(&id) {
        Some(site) => {
            site.enabled = enabled;
            (StatusCode::OK, Json(site.clone())).into_response()
        }
        None => StatusCode::NOT_FOUND.into_response(),
    }
}
