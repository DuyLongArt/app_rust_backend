use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct MealLogsRequest {
    pub name: String,
    pub fat: f32,
    pub carbs: f32,
    pub protein: f32,
    pub calories: i32,
    // Lưu ý: Không cần gửi daily_food_log_id từ Client
    // nếu bạn muốn Backend tự động lấy ngày hiện tại.
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DailyFoodLogsRequest {
pub calories_out: i32,
    pub weight_kg: f64,
    // Lưu ý: Không cần gửi daily_food_log_id từ Client
    // nếu bạn muốn Backend tự động lấy ngày hiện tại.
}