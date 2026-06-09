use axum::{
    routing::{get},
    Router
};
use crate::modules::{auth, users};


async fn health() -> &'static str {
    "OK"
}

pub fn router()->Router {
    let mut app = Router::new();
    app = app.route("/health", get(health));
    app = app.nest(
        "/users",
        users::routes::router(),
    );
    app = app.nest("/auth", auth::routes::router());

    app
}