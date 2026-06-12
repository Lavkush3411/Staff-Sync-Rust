use axum::{Json, extract::State, response::IntoResponse};
use sqlx::query;

use crate::{app::AppState, modules::users::contract::CreateUserDto};


pub async fn get_user(state:State<AppState>)-> &'static str {
    // state.db.;
    return "user";
}

pub async fn create_user(state:State<AppState>,dto:Json<CreateUserDto>)-> impl IntoResponse{
    println!("{:?}", dto);
    let db =&state.db;
    query!(r#"Insert into users (email,name,password)
    Values ($1, $2, $3)"#,dto.email,dto.name,dto.password).execute(db).await.unwrap();

    return dto;

}