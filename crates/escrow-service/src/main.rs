use axum::{
    extract::{Path, State},
    http::{header, StatusCode},
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use escrow_core::{apply_action, Action, Escrow, EscrowError, EscrowState, Party};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::Arc};
use tokio::sync::RwLock;
use uuid::Uuid;

#[derive(Clone, Default)]
struct AppState {
    escrows: Arc<RwLock<HashMap<String, Escrow>>>,
}

#[derive(Debug, Deserialize)]
struct CreateEscrowRequest {
    buyer_id: String,
    seller_id: String,
    memo: Option<String>,
}

#[derive(Debug, Serialize)]
struct CreateEscrowResponse {
    escrow_id: String,
    state: EscrowState,
}

#[derive(Debug, Deserialize)]
struct ActionRequest {
    actor_id: String,
    action: Action,
}

#[tokio::main]
async fn main() {
    let state = AppState::default();
    let app = Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/", get(index_html))
        .route("/api/escrows", post(create_escrow))
        .route("/api/escrows/:escrow_id", get(get_escrow))
        .route("/api/escrows/:escrow_id/actions", post(post_action))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080")
        .await
        .expect("bind");

    axum::serve(listener, app).await.expect("serve");
}

async fn index_html() -> impl IntoResponse {
    let html = include_str!("../../../web/index.html");
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
        html,
    )
}

async fn create_escrow(
    State(state): State<AppState>,
    Json(req): Json<CreateEscrowRequest>,
) -> Result<Json<CreateEscrowResponse>, ApiError> {
    let escrow_id = Uuid::new_v4().to_string();
    let escrow = Escrow {
        escrow_id: escrow_id.clone(),
        buyer: Party { id: req.buyer_id },
        seller: Party { id: req.seller_id },
        state: EscrowState::Draft,
        memo: req.memo,
    };

    state.escrows.write().await.insert(escrow_id.clone(), escrow);

    Ok(Json(CreateEscrowResponse {
        escrow_id,
        state: EscrowState::Draft,
    }))
}

async fn get_escrow(
    State(state): State<AppState>,
    Path(escrow_id): Path<String>,
) -> Result<Json<Escrow>, ApiError> {
    let escrows = state.escrows.read().await;
    let escrow = escrows.get(&escrow_id).cloned().ok_or(ApiError {
        status: StatusCode::NOT_FOUND,
        message: "escrow not found".to_string(),
    })?;
    Ok(Json(escrow))
}

async fn post_action(
    State(state): State<AppState>,
    Path(escrow_id): Path<String>,
    Json(req): Json<ActionRequest>,
) -> Result<Json<Escrow>, ApiError> {
    let mut escrows = state.escrows.write().await;
    let escrow = escrows.get_mut(&escrow_id).ok_or(ApiError {
        status: StatusCode::NOT_FOUND,
        message: "escrow not found".to_string(),
    })?;

    let actor = Party { id: req.actor_id };
    apply_action(escrow, &actor, req.action).map_err(ApiError::from)?;
    Ok(Json(escrow.clone()))
}

#[derive(Debug, Serialize)]
struct ApiErrorBody {
    error: String,
}

#[derive(Debug)]
struct ApiError {
    status: StatusCode,
    message: String,
}

impl From<EscrowError> for ApiError {
    fn from(value: EscrowError) -> Self {
        ApiError {
            status: StatusCode::BAD_REQUEST,
            message: value.to_string(),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        (self.status, Json(ApiErrorBody { error: self.message })).into_response()
    }
}
