use axum::{Router, routing::get};
pub fn router()->Router {
    Router::new().route("/", get(user))


}

async fn user()-> &'static str {
    return "user";
}