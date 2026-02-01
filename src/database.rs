use std::iter::Enumerate;
use sqlx::{FromRow, PgPool, Type};
use serde::{Serialize, Deserialize};
use chrono::{DateTime, NaiveDate, Utc};
// use sqlx::types::chrono::DateTime;
// use chrono::{DateTime, Utc};

// Sử dụng 'pub' thay vì 'publish'

#[derive(Serialize, Deserialize, Type, Debug, Clone, Copy, PartialEq)]
#[sqlx(type_name = "time_in_day", rename_all = "UPPERCASE")]
pub enum TimeInDay {
    BREAKFAST,
    LUNCH,
    DINNER,
    SNACK,
}

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool, // Thêm pub ở đây để các handler ở file khác có thể truy cập
}

#[derive(Serialize, Deserialize, FromRow, Clone, Debug)]
pub struct DailyFoodLogs {
    pub date: NaiveDate,
    pub weight_kg: f64,
    pub calories_out: i32,
}

#[derive(Serialize, Deserialize, FromRow, Clone, Debug)]
pub struct MealLogs {
    pub meal_log_id: i32,
    pub name: String,
    pub fat: f32,
    pub carbs: f32,
    pub protein: f32,
    pub calories: i32,
    pub eaten_at: DateTime<Utc>,
    pub time_in_day: TimeInDay, // Sử dụng enum vừa tạo
    pub daily_food_log_id: NaiveDate, // Thường là ID (i32) để liên kết bảng, không phải DateTime
}