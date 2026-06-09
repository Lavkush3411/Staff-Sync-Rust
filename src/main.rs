mod modules;
mod app;
use tokio::net::TcpListener;

use crate::app::router;


#[tokio::main]
async fn main() {
    
    let listener = TcpListener::bind("127.0.0.1:8000").await.unwrap();

    axum::serve(listener, router()).await.unwrap();
}
