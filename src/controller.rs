use axum::{routing::get, Router};
use crate::database::AppState; // Đảm bảo import đúng AppState của bạn
use crate::food_action::{add_daily_food_log, add_meal_log, get_food_logs};

pub fn food_routes() -> Router<AppState> {
    Router::new()
        .route("/foods", get(get_food_logs))
        .route("/add_meal_log", get(add_meal_log))
        .route("/add_day_log",get(add_daily_food_log))
}