use std::env;
use dotenvy::dotenv;

pub struct Config {
    pub database_url:String
}

impl Config {
    pub fn load()->Self {
        dotenv().ok();

        Self { database_url: (env::var("DATABASE_URL").expect("Database url must be set")) }
    }
}