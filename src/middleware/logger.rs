use axum::{extract::Request, middleware::Next, response::Response};

/// A purely visual middleware: prints an IN line before the request
/// continues inward, and an OUT line after the response comes back
/// out. Handy for eyeballing where a layer sits in the stack.
///
/// Not wired into `build_app()` (timing.rs already covers that
/// role there) — kept here as a minimal from_fn example you can
/// drop onto any route with `.layer(middleware::from_fn(logger_middleware))`.
#[allow(dead_code)]
pub async fn logger_middleware(req: Request, next: Next) -> Response {
    let method = req.method().clone();
    let path = req.uri().path().to_string();

    tracing::info!("[logger] IN  -> {} {}", method, path);
    let response = next.run(req).await;
    tracing::info!("[logger] OUT <- {} {} ({})", method, path, response.status());

    response
}
