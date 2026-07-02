use std::time::Instant;

use axum::{extract::Request, middleware::Next, response::Response};

/// Syntactic-form middleware: an `async fn(Request, Next) -> Response`.
/// Everything before `next.run(req).await` is inbound code, everything
/// after is outbound code — the handler itself runs inside `next.run`.
pub async fn timing_middleware(req: Request, next: Next) -> Response {
    let method = req.method().clone();
    let path = req.uri().path().to_string();

    let start = Instant::now();
    let response = next.run(req).await; // handler (and inner layers) run here
    let elapsed = start.elapsed(); // post-handler

    tracing::info!(
        "[timing] {} {} -> {} ({} ms)",
        method,
        path,
        response.status().as_u16(),
        elapsed.as_millis()
    );

    response
}
