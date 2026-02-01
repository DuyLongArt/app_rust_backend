use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use chrono::{Local, NaiveDate};
use crate::database::AppState;
use crate::food_request_object::{DailyFoodLogsRequest, MealLogsRequest};
use crate::food_vo::DailyEnergyVO;

pub async fn get_food_logs(
    State(state): State<AppState>
) -> Json<Vec<DailyEnergyVO>> {
    // Sử dụng r#"..."# để viết SQL có dấu nháy kép thoải mái
    let logs = sqlx::query_as::<_, DailyEnergyVO>(
        r#"
        SELECT
            d.date,
            d.weight_kg,
            d.calories_out,
            SUM(m.calories) as calories_in
        FROM health.daily_food_logs d
        JOIN health.meal_logs m ON d.date = m.daily_food_log_id
        GROUP BY d.date, d.weight_kg, d.calories_out
        "#
    )
        .fetch_all(&state.db)
        .await
        .expect("Không thể truy vấn dữ liệu năng lượng hàng ngày");

    Json(logs)
}
pub async fn add_meal_log(
    State(state): State<AppState>,
    Json(payload): Json<MealLogsRequest>,
)->Result<StatusCode,(StatusCode,String)>{
    let today:NaiveDate=Local::now().date_naive();
    sqlx::query!(
        r#"
         INSERT INTO health.meal_logs (name,fat,carb,protein,calories,daily_food_log_id) VALUES ($1,$2,$3,$4,$5,$6)
        "#,
        payload.name,
        payload.fat,
        payload.carbs,
        payload.protein,
        payload.calories,

        today
    ).execute(&state.db).await.expect("Error when inserting");
    Ok(StatusCode::CREATED)
}

pub async fn add_daily_food_log(
    State(state): State<AppState>,
    Json(payload): Json<DailyFoodLogsRequest>,
)->Result<StatusCode,(StatusCode,String)>{
    let today:NaiveDate=Local::now().date_naive();
    sqlx::query!(
        r#"
         INSERT INTO health.daily_food_logs (calories_out,weight_kg) VALUES ($1,$2)
        "#,
      payload.calories_out,
        payload.weight_kg,

    ).execute(&state.db).await.expect("Error when inserting");
    Ok(StatusCode::CREATED)
}