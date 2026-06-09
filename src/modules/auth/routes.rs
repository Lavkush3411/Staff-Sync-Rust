use axum::{Router, routing::post};

use crate::modules::auth::handler::login;



pub fn router()->Router {
    let mut route = Router::new();

    route = route.route("/login", post(login));


    route
}