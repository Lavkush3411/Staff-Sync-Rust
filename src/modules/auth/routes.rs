use axum::{Router, routing::post};

use crate::{app::AppState, modules::auth::handler::login};



pub fn router()->Router<AppState> {
    let mut route = Router::new();

    route = route.route("/login", post(login));


    route
}