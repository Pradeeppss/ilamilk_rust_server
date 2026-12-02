use axum::{Json, extract::{Path, State}, http::StatusCode};

use crate::{error::AppError, models::{Consumer, ConsumerStatus, CreateConsumer}, states::AppState};



// create consumer
pub async fn create_consumer(
    State(state): State<AppState>,
    Json(payload): Json<CreateConsumer>
) -> Result<(StatusCode, Json<Consumer>), AppError> {
    let name = payload.name;
    let house_name = payload.house_name;
    let identification = payload.identification.unwrap_or_else(|| "".to_string());
    let added_date = payload.added_date;
    let amount_unit = payload.amount_unit;
    let discount_per_unit = payload.discount_per_unit.unwrap_or(0);
    let discount_per_day = payload.discount_per_day.unwrap_or(0);
    let status = ConsumerStatus::Available;
    let balance: i16 = 0;

    let consumer = sqlx::query_as::<_, Consumer>(
        r#"
        INSERT INTO consumers (
            name,
            house_name,
            identification,
            added_date,
            amount_unit,
            discount_per_unit,
            discount_per_day,
            status,
            balance
        )
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
        RETURNING *
        "#
    )
    .bind(name)                 // name
    .bind(house_name)           // house name
    .bind(identification)       // identification
    .bind(added_date)           // added date
    .bind(amount_unit)          // amount of units
    .bind(discount_per_unit)    // discount per unit
    .bind(discount_per_day)     // discount per day
    .bind(status)               // status
    .bind(balance)              // balance after the previous month
    .fetch_one(&state.pool)
    .await?;

    Ok((StatusCode::CREATED, Json(consumer)))
}

pub async fn get_all(
    State(state): State<AppState>
) -> Result<Json<Vec<Consumer>>, AppError> {

    let consumers = sqlx::query_as::<_, Consumer>(
        "SELECT * FROM consumers ORDER BY id ASC"
    ).fetch_all(&state.pool).await?;

    Ok(Json(consumers))
}

pub async fn delete_consumer(
    State(state): State<AppState>,
    Path(id): Path<i64>
) -> Result<StatusCode, AppError> {
    let result = sqlx::query("DELETE FROM consumers WHERE id = ?")
        .bind(id)
        .execute(&state.pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }

    Ok(StatusCode::NO_CONTENT)
}