use axum::{
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

const API_KEY_HEADER: &str = "x-api-key";
const EXPECTED_KEY: &str = "letmein";

/// Only mounted on the `/users` sub-router (see `router.rs`) —
/// `/health` never passes through this at all, because it lives in
/// a different sub-router entirely.
pub async fn api_key_middleware(req: Request, next: Next) -> Response {
    let provided = req
        .headers()
        .get(API_KEY_HEADER)
        .and_then(|v| v.to_str().ok());

    match provided {
        Some(key) if key == EXPECTED_KEY => next.run(req).await,
        _ => (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "missing or invalid X-API-Key" })),
        )
            .into_response(),
    }
}
