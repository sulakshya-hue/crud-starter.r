use std::sync::Arc;
use std::time::Instant;

use axum::{
    extract::{Request, State},
    http::{Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use tokio::sync::Mutex;

struct TokenBucket {
    capacity: f64,
    tokens: f64,
    refill_rate: f64, // tokens added per second
    last_refill: Instant,
}

/// `from_fn` can't pass extra state in — only `Request` and `Next`.
/// `from_fn_with_state` is the variant that does, and it requires
/// the state type to be `Clone`. Since ours is just an `Arc<Mutex<_>>`
/// underneath, cloning is a cheap refcount bump.
#[derive(Clone)]
pub struct RateLimiterState {
    inner: Arc<Mutex<TokenBucket>>,
}

impl RateLimiterState {
    pub fn new(capacity: f64, refill_rate: f64) -> Self {
        Self {
            inner: Arc::new(Mutex::new(TokenBucket {
                capacity,
                tokens: capacity,
                refill_rate,
                last_refill: Instant::now(),
            })),
        }
    }

    async fn try_consume(&self) -> bool {
        let mut bucket = self.inner.lock().await;

        let now = Instant::now();
        let elapsed = now.duration_since(bucket.last_refill).as_secs_f64();
        bucket.last_refill = now;

        bucket.tokens = (bucket.tokens + elapsed * bucket.refill_rate).min(bucket.capacity);

        if bucket.tokens >= 1.0 {
            bucket.tokens -= 1.0;
            true
        } else {
            false
        }
    }
}

/// Layered onto the whole `/users` sub-router, but only actually
/// does anything for POST — everything else passes straight through.
/// This is the "internal check" style of selective middleware,
/// which is simpler than route-level layering when the rule is a
/// simple 1:1 (one method -> one behavior).
pub async fn rate_limit_middleware(
    State(state): State<RateLimiterState>,
    req: Request,
    next: Next,
) -> Response {
    if req.method() != Method::POST {
        return next.run(req).await;
    }

    if state.try_consume().await {
        next.run(req).await
    } else {
        (
            StatusCode::TOO_MANY_REQUESTS,
            Json(json!({ "error": "rate limit exceeded, try again shortly" })),
        )
            .into_response()
    }
}
