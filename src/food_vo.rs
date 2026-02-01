
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Serialize, Deserialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct DailyEnergyVO{
    pub date: NaiveDate,
    pub weight_kg:f64,
    pub calories_out:i32,
    pub calories_in: i64,
}
