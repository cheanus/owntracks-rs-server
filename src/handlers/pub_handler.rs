use axum::extract::State;
use axum::http::HeaderMap;
use axum::Json;
use serde_json::Value;
use sqlx::PgPool;

use crate::errors::AppError;
use crate::models::OwntracksPayload;

fn extract_user_device(headers: &HeaderMap, body: &OwntracksPayload) -> (String, String) {
    let user = headers
        .get("X-Limit-U")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
        .or_else(|| {
            body.topic.as_ref().and_then(|t| t.split('/').nth(1).map(|s| s.to_string()))
        })
        .unwrap_or_else(|| "unknown".to_string());

    let device = headers
        .get("X-Limit-D")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
        .or_else(|| {
            body.topic.as_ref().and_then(|t| t.split('/').nth(2).map(|s| s.to_string()))
        })
        .unwrap_or_else(|| "unknown".to_string());

    (user, device)
}

pub async fn handle_pub(
    State(pool): State<PgPool>,
    headers: HeaderMap,
    body: Option<Json<Value>>,
) -> Result<Json<Value>, AppError> {
    let Some(Json(value)) = body else {
        return Ok(Json(serde_json::json!([])));
    };

    let _type = value.get("_type").and_then(|v| v.as_str()).unwrap_or("");
    if _type != "location" {
        return Ok(Json(serde_json::json!([])));
    }

    let payload: OwntracksPayload = serde_json::from_value(value.clone())?;

    let (lat, lon, tst) = match (payload.lat, payload.lon, payload.tst) {
        (Some(lat), Some(lon), Some(tst)) => (lat, lon, tst),
        _ => return Err(AppError::MissingFields("lat, lon, tst are required".into())),
    };

    let (user_name, device) = extract_user_device(&headers, &payload);

    let tst_ts = chrono::DateTime::from_timestamp(tst, 0)
        .ok_or_else(|| AppError::InvalidParams("invalid tst timestamp".into()))?;

    let raw_json = value.clone();

    sqlx::query(
        r#"
        INSERT INTO locations (user_name, device, tst, lat, lon, acc, alt, batt, bs, cog, vel, vac, tid, t, conn, tag, inregions, inrids, raw_json)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19)
        ON CONFLICT ON CONSTRAINT uq_location DO NOTHING
        "#
    )
    .bind(&user_name)
    .bind(&device)
    .bind(tst_ts)
    .bind(lat)
    .bind(lon)
    .bind(payload.acc)
    .bind(payload.alt)
    .bind(payload.batt)
    .bind(payload.bs)
    .bind(payload.cog)
    .bind(payload.vel)
    .bind(payload.vac)
    .bind(&payload.tid)
    .bind(&payload.t)
    .bind(&payload.conn)
    .bind(&payload.tag)
    .bind(&payload.inregions)
    .bind(&payload.inrids)
    .bind(&raw_json)
    .execute(&pool)
    .await?;

    Ok(Json(serde_json::json!([])))
}
