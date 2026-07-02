use std::collections::HashMap;
use std::sync::Arc;

use tokio::sync::RwLock;

use crate::models::User;

/// `AppState` is cheap to clone: every field is an `Arc`, so cloning
/// just bumps a refcount. This is what makes it safe to hand a copy
/// to every handler and every `State<AppState>` extractor.
#[derive(Clone)]
pub struct AppState {
    pub users: Arc<RwLock<HashMap<u64, User>>>,
    pub next_id: Arc<RwLock<u64>>,
}

impl AppState {
    pub fn new() -> Self {
        let mut users = HashMap::new();
        users.insert(
            1,
            User {
                id: 1,
                name: "Neo".to_string(),
                email: "neo@zion.io".to_string(),
            },
        );
        users.insert(
            2,
            User {
                id: 2,
                name: "Trinity".to_string(),
                email: "trinity@zion.io".to_string(),
            },
        );

        Self {
            users: Arc::new(RwLock::new(users)),
            next_id: Arc::new(RwLock::new(3)),
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
