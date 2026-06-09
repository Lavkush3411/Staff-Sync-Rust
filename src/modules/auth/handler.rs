use axum::Json;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize,Debug)]
pub struct AuthPayload{
    email:String,
    password:String
}

pub async fn login(auth_payload : Json<AuthPayload>){
    println!("{:?}",auth_payload);

}