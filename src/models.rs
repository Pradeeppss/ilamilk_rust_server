use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;


#[derive(Clone, Serialize, FromRow)]
pub struct Consumer {
    pub id: i64,
    pub name: String,
    pub house_name: String,
    pub identification: String,
    pub added_date: String,
    pub amount_unit: i8,
    pub discount_per_unit: i8,
    pub discount_per_day: i8,
    pub status: ConsumerStatus,
    pub balance: i16, 
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "TEXT", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum ConsumerStatus {
    Available,
    Unavailable,
}

#[derive(Deserialize)]
pub struct CreateConsumer {
    pub name: String,
    pub house_name: String,
    pub identification: Option<String>,
    pub amount_unit: i8,
    pub discount_per_unit: Option<i8>,
    pub discount_per_day: Option<i8>,
    pub added_date: String,
}

// #[derive(Deserialize)]
// pub struct UpdateConsumer {
//     pub name: Option<String>,
//     pub house_name: Option<String>,
//     pub identification: Option<String>,
//     pub added_date: Option<i32>,
//     pub amount_unit: Option<i8>,
//     pub discount_per_unit: Option<i8>,
//     pub discount_per_day: Option<i8>,
//     pub status: Option<String>,
//     pub balance: Option<i16>, 
// }