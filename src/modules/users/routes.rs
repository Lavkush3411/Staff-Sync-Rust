use axum::{Router, extract::State, routing::get};

use crate::{app::AppState, modules::users::handler::{create_user, get_user}};
pub fn router()->Router<AppState> {
    Router::new().route("/", get(get_user).post(create_user))


}
