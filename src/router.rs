use std::time::Duration;

use axum::{
    http::{header, HeaderName, HeaderValue, Method},
    middleware,
    routing::get,
    Router,
};
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use crate::{
    middleware::{
        api_key_middleware, rate_limit_middleware, request_id_middleware, timing_middleware,
        RateLimiterState,
    },
    routes,
    state::AppState,
};

pub fn build_app() -> Router {
    let state = AppState::new();
    let rate_state = RateLimiterState::new(5.0, 1.0); // burst of 5, refills 1/sec

    // /users/{id}: GET, PATCH, DELETE all get timing + auth.
    // MethodRouter::layer applies the layer to just this route.
    let users_id = routes::users::read_user_route()
        .merge(routes::users::update_user_route())
        .merge(routes::users::delete_user_route())
        .layer(middleware::from_fn(timing_middleware))
        .layer(middleware::from_fn(api_key_middleware));

    // /users: GET (list) and POST (create), same timing + auth.
    let users_root = routes::users::create_user_route()
        .merge(routes::users::list_users_route())
        .layer(middleware::from_fn(timing_middleware))
        .layer(middleware::from_fn(api_key_middleware));

    // The rate limiter is layered onto the whole /users sub-router
    // (pattern 1: "apply to a sub-router"), but only actually acts
    // on POST — see the internal check inside rate_limit_middleware.
    let users: Router<AppState> = Router::new()
        .route("/{id}", users_id)
        .route("/", users_root)
        .layer(middleware::from_fn_with_state(
            rate_state,
            rate_limit_middleware,
        ));

    // /health: no layers at all. It's in its own sub-router, so the
    // auth layer above never even sees it.
    let health: Router<AppState> = Router::new().route("/health", get(routes::health::health));

    let v1 = Router::new().merge(health).nest("/users", users);

    Router::new()
        .nest("/api/v1", v1)
        // Outer layers, applied to the whole app. Remember: the LAST
        // .layer() call is the OUTERMOST at request time.
        .layer(middleware::from_fn(request_id_middleware)) // 3rd outermost
        .layer(cors_layer()) // 2nd outermost
        .layer(TraceLayer::new_for_http()) // outermost of all
        .with_state(state)
}

/// CORS is not a function — it's a `tower_http::cors::CorsLayer`
/// struct. It has to sit outermost: a CORS preflight is an OPTIONS
/// request browsers send *before* the real request, and if a
/// disallowed origin hits your auth middleware you've already
/// wasted work. CORS short-circuits at the very edge.
fn cors_layer() -> CorsLayer {
    CorsLayer::new()
        .allow_origin("http://localhost:3000".parse::<HeaderValue>().unwrap())
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE])
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            HeaderName::from_static("x-api-key"),
        ])
        .max_age(Duration::from_secs(3600))
}
