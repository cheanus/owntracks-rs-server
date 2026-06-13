use axum::extract::State;
use axum::http::HeaderMap;
use axum::Json;
use serde_json::Value;
use sqlx::PgPool;

use crate::errors::AppError;
use crate::models::{
    OwntracksPayload, TransitionPayload, WaypointPayload,
};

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

    match _type {
        "location" => handle_location(&pool, &headers, value).await,
        "transition" => handle_transition(&pool, &headers, value).await,
        "waypoint" => handle_waypoint(&pool, &headers, value).await,
        _ => Ok(Json(serde_json::json!([]))),
    }
}

async fn handle_location(
    pool: &PgPool,
    headers: &HeaderMap,
    value: Value,
) -> Result<Json<Value>, AppError> {
    let payload: OwntracksPayload = serde_json::from_value(value.clone())?;

    let (lat, lon, tst) = match (payload.lat, payload.lon, payload.tst) {
        (Some(lat), Some(lon), Some(tst)) => (lat, lon, tst),
        _ => return Err(AppError::MissingFields("lat, lon, tst are required".into())),
    };

    let (user_name, device) = extract_user_device(headers, &payload);

    let tst_ts = chrono::DateTime::from_timestamp(tst, 0)
        .ok_or_else(|| AppError::InvalidParams("invalid tst timestamp".into()))?;

    let raw_json = value;

    sqlx::query(
        r#"
        INSERT INTO locations (user_name, device, tst, lat, lon, acc, alt, batt, bs, cog, vel, vac, tid, t, conn, tag, inregions, inrids, raw_json)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19)
        ON CONFLICT ON CONSTRAINT uq_location DO NOTHING
        "#,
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
    .execute(pool)
    .await?;

    Ok(Json(serde_json::json!([])))
}

async fn handle_transition(
    pool: &PgPool,
    headers: &HeaderMap,
    value: Value,
) -> Result<Json<Value>, AppError> {
    let payload: TransitionPayload = serde_json::from_value(value.clone())?;

    let event = payload.event.unwrap_or_default();
    let tst = payload.tst.unwrap_or(0);
    let tst_ts = chrono::DateTime::from_timestamp(tst, 0)
        .ok_or_else(|| AppError::InvalidParams("invalid tst timestamp".into()))?;

    let wtst_ts = payload.wtst.and_then(|ts| chrono::DateTime::from_timestamp(ts, 0));

    let (user_name, device) = {
        let payload_for_extract = OwntracksPayload {
            _type: "transition".to_string(),
            lat: None,
            lon: None,
            tst: None,
            acc: None,
            alt: None,
            batt: None,
            bs: None,
            cog: None,
            vel: None,
            vac: None,
            tid: payload.tid.clone(),
            t: None,
            conn: None,
            tag: None,
            inregions: None,
            inrids: None,
            topic: payload.topic.clone(),
        };
        extract_user_device(headers, &payload_for_extract)
    };

    let raw_json = value;

    sqlx::query(
        r#"
        INSERT INTO transitions (user_name, device, event, descr, lat, lon, tst, wtst, t, rid, acc, tid, raw_json)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
        ON CONFLICT ON CONSTRAINT uq_transition DO NOTHING
        "#,
    )
    .bind(&user_name)
    .bind(&device)
    .bind(&event)
    .bind(&payload.desc)
    .bind(payload.lat)
    .bind(payload.lon)
    .bind(tst_ts)
    .bind(wtst_ts)
    .bind(&payload.t)
    .bind(&payload.rid)
    .bind(payload.acc)
    .bind(&payload.tid)
    .bind(&raw_json)
    .execute(pool)
    .await?;

    Ok(Json(serde_json::json!([])))
}

async fn handle_waypoint(
    pool: &PgPool,
    headers: &HeaderMap,
    value: Value,
) -> Result<Json<Value>, AppError> {
    let payload: WaypointPayload = serde_json::from_value(value.clone())?;

    let desc = payload.desc.unwrap_or_default();
    let tst = payload.tst.unwrap_or(0);
    let tst_ts = chrono::DateTime::from_timestamp(tst, 0)
        .ok_or_else(|| AppError::InvalidParams("invalid tst timestamp".into()))?;

    let (user_name, device) = {
        let payload_for_extract = OwntracksPayload {
            _type: "waypoint".to_string(),
            lat: None,
            lon: None,
            tst: None,
            acc: None,
            alt: None,
            batt: None,
            bs: None,
            cog: None,
            vel: None,
            vac: None,
            tid: None,
            t: None,
            conn: None,
            tag: None,
            inregions: None,
            inrids: None,
            topic: payload.topic.clone(),
        };
        extract_user_device(headers, &payload_for_extract)
    };

    let raw_json = value;

    sqlx::query(
        r#"
        INSERT INTO waypoints (user_name, device, descr, lat, lon, rad, tst, rid, uuid, major, minor, raw_json)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
        ON CONFLICT ON CONSTRAINT uq_waypoint DO UPDATE SET
            lat = EXCLUDED.lat,
            lon = EXCLUDED.lon,
            rad = EXCLUDED.rad,
            tst = EXCLUDED.tst,
            rid = EXCLUDED.rid,
            uuid = EXCLUDED.uuid,
            major = EXCLUDED.major,
            minor = EXCLUDED.minor,
            raw_json = EXCLUDED.raw_json
        "#,
    )
    .bind(&user_name)
    .bind(&device)
    .bind(&desc)
    .bind(payload.lat)
    .bind(payload.lon)
    .bind(payload.rad)
    .bind(tst_ts)
    .bind(&payload.rid)
    .bind(&payload.uuid)
    .bind(payload.major)
    .bind(payload.minor)
    .bind(&raw_json)
    .execute(pool)
    .await?;

    Ok(Json(serde_json::json!([])))
}
