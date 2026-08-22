mod db;
mod models;
mod routes;

use axum::{
    routing::get,
    Router,
};
use dotenv::dotenv;
use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    dotenv().ok();

    let pool = db::connect_db().await;
    db::create_tables(&pool).await;

    let app = Router::new()
        .route("/", get(routes::home::home))
        .route("/login", get(routes::auth::login_page).post(routes::auth::login))
        .route("/register", get(routes::auth::register_page).post(routes::auth::register))
        .route("/assets", get(routes::asset::list_assets))
        .route("/assets/create", get(routes::asset::create_asset_page).post(routes::asset::create_asset))
        .route("/assets/:id/update", get(routes::asset::update_asset_page).post(routes::asset::update_asset))
        .fallback(routes::not_found)
        .with_state(pool);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Server running on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
