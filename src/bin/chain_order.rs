//! Standalone demo of middleware execution order. Not wired into the
//! main app — this is its own tiny server so the logs stay easy to
//! read in isolation.
//!
//! Run it:
//!   RUST_LOG=info cargo run --bin chain_order
//! Then, in another shell:
//!   curl http://127.0.0.1:3011/api/v1/users/1
//!
//! Layers are added in source order A, B, C, D, E, F. Because the
//! LAST `.layer()` call is the OUTERMOST at request time, F ends up
//! wrapping everything most tightly (closest to the handler) and A
//! ends up outermost (first to see the request, last to see the
//! response). Watch the IN/OUT lines print in that order.
//!
//! Note: `TraceLayer` (tower-http) produces its own structured
//! tracing output rather than a literal "[A:trace]" line — it's
//! wired in here as the real outermost layer, genuinely first-in /
//! last-out, even though its log format differs from the others.

use axum::{
    extract::Request, middleware, middleware::Next, response::Response, routing::get, Json,
    Router,
};
use serde_json::{json, Value};
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

async fn handler() -> Json<Value> {
    Json(json!({ "id": 1, "name": "demo-user" }))
}

macro_rules! labeled_middleware {
    ($fn_name:ident, $label:literal) => {
        async fn $fn_name(req: Request, next: Next) -> Response {
            let method = req.method().clone();
            let path = req.uri().path().to_string();
            tracing::info!("[{}] IN  -> {} {}", $label, method, path);
            let response = next.run(req).await;
            tracing::info!("[{}] OUT <- {}", $label, response.status());
            response
        }
    };
}

labeled_middleware!(b_cors, "B:cors");
labeled_middleware!(c_request_id, "C:request_id");
labeled_middleware!(d_timing, "D:timing");
labeled_middleware!(e_auth, "E:auth");
labeled_middleware!(f_rate_limit, "F:rate_limit");

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let app = Router::new()
        .route("/api/v1/users/{id}", get(handler))
        // Innermost-first in source ...
        .layer(middleware::from_fn(f_rate_limit))
        .layer(middleware::from_fn(e_auth))
        .layer(middleware::from_fn(d_timing))
        .layer(middleware::from_fn(c_request_id))
        .layer(middleware::from_fn(b_cors))
        // ... outermost-last: TraceLayer stands in for "[A:trace]".
        .layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3011")
        .await
        .expect("failed to bind 127.0.0.1:3011");

    tracing::info!(
        "chain_order demo listening on {}",
        listener.local_addr().unwrap()
    );
    tracing::info!("try: curl http://127.0.0.1:3011/api/v1/users/1");

    axum::serve(listener, app).await.expect("server error");
}
