mod database;

mod food_action;
mod food_vo;
mod food_request_object;
mod controller;

use database::AppState;
use axum::Router;
use dotenvy::dotenv; // Khuyên dùng dotenvy vì nó được duy trì tốt hơn
use std::env;
use axum::routing::get;
use sqlx::PgPool;
use crate::controller::food_routes;
use crate::food_action::get_food_logs;



#[tokio::main]
async fn main() {
    // dotenvy::dotenv().ok();
    dotenv().ok();
    // let db_url = std::env::var("DATABASE_URL").unwrap();

    // dotenv().ok();

    let database_url = env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set in .env file");
    println!("Connecting to {}", database_url);
    let pool = PgPool::connect(&database_url).await.unwrap();

    let state = AppState { db: pool };


    let controller=food_routes();
    let app = Router::new()
        .nest("/rust_food", controller)
        .with_state(state)
        ;// Nhúng các route con
        // .with_state(shared_state);    //
    let listener = tokio::net::TcpListener::bind("0.0.0.0:9999").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}