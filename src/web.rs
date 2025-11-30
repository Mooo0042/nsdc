use axum::{
    extract::{Json, State},
    http::StatusCode,
    response::{IntoResponse, Html},
    routing::{get, post},
    Router,
};
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use uuid::Uuid;
use std::collections::HashMap;
use tokio::sync::RwLock;

use crate::database::Database;
use crate::models::*;

type SessionStore = Arc<RwLock<HashMap<String, i64>>>;

struct AppState {
    db: Arc<Database>,
    sessions: SessionStore,
}

pub async fn start_server(db: Arc<Database>) -> anyhow::Result<()> {
    let sessions: SessionStore = Arc::new(RwLock::new(HashMap::new()));

    let state = Arc::new(AppState {
        db,
        sessions,
    });

    let app = Router::new()
        .route("/", get(serve_dashboard))
        .route("/setup", post(setup_guild))
        .route("/login", post(login))
        .route("/config", post(get_config))
        .route("/patterns/add", post(add_pattern))
        .route("/patterns/remove", post(remove_pattern))
        .route("/roles/add", post(add_role))
        .route("/roles/remove", post(remove_role))
        .route("/trap-channel", post(set_trap_channel))
        .layer(CorsLayer::permissive())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await?;
    tracing::info!("Web server listening on http://0.0.0.0:8080");
    axum::serve(listener, app).await?;

    Ok(())
}

async fn serve_dashboard() -> Html<&'static str> {
    Html(include_str!("../dashboard.html"))
}

async fn setup_guild(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateGuildConfig>,
) -> impl IntoResponse {
    match state.db.get_guild_config(payload.guild_id).await {
        Ok(Some(_)) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(ApiResponse::<String> {
                    success: false,
                    data: None,
                    message: "Guild already configured".to_string(),
                }),
            );
        }
        Ok(None) => {}
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<String> {
                    success: false,
                    data: None,
                    message: format!("Database error: {}", e),
                }),
            );
        }
    }

    match state.db.create_guild_config(payload.guild_id, &payload.password).await {
        Ok(_config) => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: Some("Guild configured successfully".to_string()),
                message: "Setup complete".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<String> {
                success: false,
                data: None,
                message: format!("Failed to setup guild: {}", e),
            }),
        ),
    }
}

async fn login(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<LoginRequest>,
) -> impl IntoResponse {
    match state.db.verify_password(payload.guild_id, &payload.password).await {
        Ok(true) => {
            let token = Uuid::new_v4().to_string();
            state.sessions.write().await.insert(token.clone(), payload.guild_id);

            (
                StatusCode::OK,
                Json(LoginResponse {
                    success: true,
                    token: Some(token),
                    message: "Login successful".to_string(),
                }),
            )
        }
        Ok(false) => (
            StatusCode::UNAUTHORIZED,
            Json(LoginResponse {
                success: false,
                token: None,
                message: "Invalid credentials".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(LoginResponse {
                success: false,
                token: None,
                message: format!("Error: {}", e),
            }),
        ),
    }
}

async fn verify_token(sessions: &SessionStore, guild_id: i64, token: &str) -> bool {
    let sessions = sessions.read().await;
    sessions.get(token) == Some(&guild_id)
}

async fn get_config(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<LoginRequest>,
) -> impl IntoResponse {
    if !verify_token(&state.sessions, payload.guild_id, &payload.password).await {
        return (
            StatusCode::UNAUTHORIZED,
            Json(ApiResponse::<GuildConfig> {
                success: false,
                data: None,
                message: "Invalid token".to_string(),
            }),
        );
    }

    match state.db.get_guild_config(payload.guild_id).await {
        Ok(Some(config)) => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: Some(config),
                message: "Success".to_string(),
            }),
        ),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<GuildConfig> {
                success: false,
                data: None,
                message: "Guild not configured".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<GuildConfig> {
                success: false,
                data: None,
                message: format!("Error: {}", e),
            }),
        ),
    }
}

async fn add_pattern(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<AddPatternRequest>,
) -> impl IntoResponse {
    if !verify_token(&state.sessions, payload.guild_id, &payload.token).await {
        return (
            StatusCode::UNAUTHORIZED,
            Json(ApiResponse::<String> {
                success: false,
                data: None,
                message: "Invalid token".to_string(),
            }),
        );
    }

    match state.db.add_banned_pattern(payload.guild_id, payload.pattern).await {
        Ok(_) => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: Some("Pattern added".to_string()),
                message: "Success".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<String> {
                success: false,
                data: None,
                message: format!("Error: {}", e),
            }),
        ),
    }
}

async fn remove_pattern(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<RemovePatternRequest>,
) -> impl IntoResponse {
    if !verify_token(&state.sessions, payload.guild_id, &payload.token).await {
        return (
            StatusCode::UNAUTHORIZED,
            Json(ApiResponse::<String> {
                success: false,
                data: None,
                message: "Invalid token".to_string(),
            }),
        );
    }

    match state.db.remove_banned_pattern(payload.guild_id, &payload.pattern).await {
        Ok(_) => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: Some("Pattern removed".to_string()),
                message: "Success".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<String> {
                success: false,
                data: None,
                message: format!("Error: {}", e),
            }),
        ),
    }
}

async fn add_role(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<AddRoleRequest>,
) -> impl IntoResponse {
    if !verify_token(&state.sessions, payload.guild_id, &payload.token).await {
        return (
            StatusCode::UNAUTHORIZED,
            Json(ApiResponse::<String> {
                success: false,
                data: None,
                message: "Invalid token".to_string(),
            }),
        );
    }

    match state.db.add_protected_role(payload.guild_id, payload.role_id).await {
        Ok(_) => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: Some("Role added".to_string()),
                message: "Success".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<String> {
                success: false,
                data: None,
                message: format!("Error: {}", e),
            }),
        ),
    }
}

async fn remove_role(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<RemoveRoleRequest>,
) -> impl IntoResponse {
    if !verify_token(&state.sessions, payload.guild_id, &payload.token).await {
        return (
            StatusCode::UNAUTHORIZED,
            Json(ApiResponse::<String> {
                success: false,
                data: None,
                message: "Invalid token".to_string(),
            }),
        );
    }

    match state.db.remove_protected_role(payload.guild_id, payload.role_id).await {
        Ok(_) => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: Some("Role removed".to_string()),
                message: "Success".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<String> {
                success: false,
                data: None,
                message: format!("Error: {}", e),
            }),
        ),
    }
}

async fn set_trap_channel(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<SetTrapChannelRequest>,
) -> impl IntoResponse {
    if !verify_token(&state.sessions, payload.guild_id, &payload.token).await {
        return (
            StatusCode::UNAUTHORIZED,
            Json(ApiResponse::<String> {
                success: false,
                data: None,
                message: "Invalid token".to_string(),
            }),
        );
    }

    match state.db.update_trap_channel(payload.guild_id, payload.channel_id).await {
        Ok(_) => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: Some("Trap channel updated".to_string()),
                message: "Success".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<String> {
                success: false,
                data: None,
                message: format!("Error: {}", e),
            }),
        ),
    }
}
