use crate::states::AppState;

mod models;
mod states;
mod handlers;
mod routes;
mod error;
mod db;


#[tokio::main]
async fn main() {

    let pool = db::sqlite_db().await.expect("Failed to connect to db");
    let state = AppState::new(pool);
    let app = routes::app(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    println!("server running on port 3000"); 

    axum::serve(listener, app).await.unwrap();
}
