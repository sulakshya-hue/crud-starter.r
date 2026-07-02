//! The un-sugared form of a middleware: a `tower::Layer` that wraps
//! a `tower::Service`. `axum::middleware::from_fn` (used everywhere
//! else in this project) is sugar that implements exactly this
//! pattern for you. You will not write this by hand 99% of the
//! time — read it once to see what's underneath `from_fn`.
//!
//! Not wired into `router.rs`. It's here as a reference; the
//! assignment goals ask you to write a second one (for `timing`).

#![allow(dead_code)]

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Instant;

use axum::{body::Body, extract::Request, response::Response};
use tower::{Layer, Service};

/// A `Layer` is just a factory: given an inner `Service`, produce a
/// new `Service` that wraps it.
#[derive(Clone)]
pub struct RawTimingLayer;

impl<S> Layer<S> for RawTimingLayer {
    type Service = RawTimingService<S>;

    fn layer(&self, inner: S) -> Self::Service {
        RawTimingService { inner }
    }
}

/// A `Service` is anything with `poll_ready` (are we ready to accept
/// a request?) and `call` (handle one request, return a future of
/// the response). This is the trait that handlers, routers, and
/// middleware all ultimately implement.
#[derive(Clone)]
pub struct RawTimingService<S> {
    inner: S,
}

impl<S> Service<Request<Body>> for RawTimingService<S>
where
    S: Service<Request<Body>, Response = Response> + Clone + Send + 'static,
    S::Future: Send + 'static,
{
    type Response = S::Response;
    type Error = S::Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, req: Request<Body>) -> Self::Future {
        // Services must be ready before `call`, and futures can be
        // polled out of order, so it's standard practice to swap in
        // a fresh clone and drive that one instead of `self.inner`.
        let mut inner = self.inner.clone();

        let method = req.method().clone();
        let path = req.uri().path().to_string();

        Box::pin(async move {
            let start = Instant::now();
            let response = inner.call(req).await?;
            let elapsed = start.elapsed();

            tracing::info!(
                "[tower_service] {} {} -> {} ({} ms)",
                method,
                path,
                response.status().as_u16(),
                elapsed.as_millis()
            );

            Ok(response)
        })
    }
}
