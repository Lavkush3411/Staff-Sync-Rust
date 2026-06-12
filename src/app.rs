use axum::{
    routing::{get},
    Router
};
use crate::modules::{auth, users};
use crate::config::Config;
use sqlx::PgPool;

#[derive(Clone)]
pub struct AppState{
    pub db:PgPool
}


async fn health() -> &'static str {
    "OK"
}

pub async fn router()->Router {
    let config = Config::load();

    let mut app = Router::new();
    let pool = match PgPool::connect(&config.database_url).await {
        Ok(pool)=>{
            println!("Database connection success");
            pool
        },
        Err(err)=> {
            panic!("Db failuer {}",err);
        }
    };

    let state = AppState {
            db:pool
    };

    app = app.route("/health", get(health));
    app = app.nest(
        "/users",
        users::routes::router(),
    );
    app = app.nest("/auth", auth::routes::router());

    app.with_state(state)
}