use axum::{
    extract::{Path, Query, State},
    routing::{delete, get, patch, post, MethodRouter},
    Json, Router,
};

use crate::{
    error::AppError,
    models::{ListQuery, NewUser, UpdateUser, User},
    state::AppState,
};

/// Full CRUD sub-router, unlayered. This is the Step 2/3 shape from
/// the README — a plain sub-router before any middleware enters the
/// picture. `router.rs` builds the real, selectively-layered version
/// by hand instead of calling this, so it's kept here for reference.
#[allow(dead_code)]
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_users).post(create_user))
        .route(
            "/{id}",
            get(read_user).patch(update_user).delete(delete_user),
        )
}

/// Exposed separately so `router.rs` can layer middleware onto just
/// the GET `/users/{id}` route, mirroring the README's "apply to a
/// single route" pattern.
pub fn read_user_route() -> MethodRouter<AppState> {
    get(read_user)
}

pub fn update_user_route() -> MethodRouter<AppState> {
    patch(update_user)
}

pub fn delete_user_route() -> MethodRouter<AppState> {
    delete(delete_user)
}

pub fn create_user_route() -> MethodRouter<AppState> {
    post(create_user)
}

pub fn list_users_route() -> MethodRouter<AppState> {
    get(list_users)
}

pub async fn list_users(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> Json<Vec<User>> {
    let users = state.users.read().await;
    let mut list: Vec<User> = users.values().cloned().collect();
    list.sort_by_key(|u| u.id);

    let offset = query.offset.unwrap_or(0);
    let limit = query.limit.unwrap_or(list.len());

    let page = list.into_iter().skip(offset).take(limit).collect();
    Json(page)
}

pub async fn create_user(
    State(state): State<AppState>,
    Json(new_user): Json<NewUser>,
) -> Result<Json<User>, AppError> {
    if new_user.name.trim().is_empty() {
        return Err(AppError::BadRequest("name must not be empty".to_string()));
    }
    if new_user.email.trim().is_empty() {
        return Err(AppError::BadRequest("email must not be empty".to_string()));
    }

    let mut next_id = state.next_id.write().await;
    let id = *next_id;
    *next_id += 1;

    let user = User {
        id,
        name: new_user.name,
        email: new_user.email,
    };

    state.users.write().await.insert(id, user.clone());
    Ok(Json(user))
}

pub async fn read_user(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<User>, AppError> {
    state
        .users
        .read()
        .await
        .get(&id)
        .cloned()
        .map(Json)
        .ok_or_else(|| AppError::NotFound(format!("user {id} not found")))
}

pub async fn update_user(
    State(state): State<AppState>,
    Path(id): Path<u64>,
    Json(patch): Json<UpdateUser>,
) -> Result<Json<User>, AppError> {
    let mut users = state.users.write().await;
    let user = users
        .get_mut(&id)
        .ok_or_else(|| AppError::NotFound(format!("user {id} not found")))?;

    if let Some(name) = patch.name {
        user.name = name;
    }
    if let Some(email) = patch.email {
        user.email = email;
    }

    Ok(Json(user.clone()))
}

pub async fn delete_user(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<User>, AppError> {
    state
        .users
        .write()
        .await
        .remove(&id)
        .map(Json)
        .ok_or_else(|| AppError::NotFound(format!("user {id} not found")))
}
