use axum::{Router, routing::get};

use crate::app::AppState;
pub fn router()->Router<AppState> {
    Router::new().route("/", get(user))


}

async fn user()-> &'static str {
    return "user";
}