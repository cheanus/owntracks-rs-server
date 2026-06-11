use axum::extract::{Query, State};
use axum::Json;
use serde_json::{json, Value};
use sqlx::PgPool;

use crate::errors::AppError;
use crate::models::{
    GeoJsonFeature, GeoJsonFeatureCollection, GeoJsonGeometry, LatestLocation, LatestQuery,
    Location, LocationQuery, LocationResponse,
};

pub async fn handle_locations(
    State(pool): State<PgPool>,
    Query(params): Query<LocationQuery>,
) -> Result<Json<Value>, AppError> {
    let limit = params.limit.unwrap_or(100).min(1000);

    let locations = if let Some(ref device) = params.device {
        sqlx::query_as::<_, Location>(
            r#"
            SELECT id, user_name, device, tst, lat, lon, acc, alt, batt, bs, cog, vel, vac, tid, t, conn, tag, inregions, inrids
            FROM locations
            WHERE user_name = $1 AND device = $2
              AND ($3::bigint IS NULL OR tst >= to_timestamp($3::double precision))
              AND ($4::bigint IS NULL OR tst <= to_timestamp($4::double precision))
            ORDER BY tst DESC
            LIMIT $5
            "#,
        )
        .bind(&params.user)
        .bind(device)
        .bind(params.from)
        .bind(params.to)
        .bind(limit)
        .fetch_all(&pool)
        .await?
    } else {
        sqlx::query_as::<_, Location>(
            r#"
            SELECT id, user_name, device, tst, lat, lon, acc, alt, batt, bs, cog, vel, vac, tid, t, conn, tag, inregions, inrids
            FROM locations
            WHERE user_name = $1
              AND ($2::bigint IS NULL OR tst >= to_timestamp($2::double precision))
              AND ($3::bigint IS NULL OR tst <= to_timestamp($3::double precision))
            ORDER BY tst DESC
            LIMIT $4
            "#,
        )
        .bind(&params.user)
        .bind(params.from)
        .bind(params.to)
        .bind(limit)
        .fetch_all(&pool)
        .await?
    };

    let use_geojson = params.format.as_deref() == Some("geojson");

    if use_geojson {
        let features: Vec<GeoJsonFeature> = locations
            .into_iter()
            .map(|l| GeoJsonFeature {
                feature_type: "Feature".to_string(),
                geometry: GeoJsonGeometry {
                    geometry_type: "Point".to_string(),
                    coordinates: [l.lon, l.lat],
                },
                properties: json!({
                    "tst": l.tst.timestamp(),
                    "device": l.device,
                    "user": l.user_name,
                    "batt": l.batt,
                    "acc": l.acc,
                    "alt": l.alt,
                    "vel": l.vel,
                    "tid": l.tid,
                }),
            })
            .collect();

        Ok(Json(json!(GeoJsonFeatureCollection {
            geojson_type: "FeatureCollection".to_string(),
            features,
        })))
    } else {
        let responses: Vec<LocationResponse> = locations.into_iter().map(Into::into).collect();
        Ok(Json(json!(responses)))
    }
}

pub async fn handle_latest(
    State(pool): State<PgPool>,
    Query(params): Query<LatestQuery>,
) -> Result<Json<Value>, AppError> {
    let locations = sqlx::query_as::<_, LatestLocation>(
        r#"
        SELECT DISTINCT ON (device) device, tst, lat, lon, batt, tid
        FROM locations
        WHERE user_name = $1
        ORDER BY device, tst DESC
        "#,
    )
    .bind(&params.user)
    .fetch_all(&pool)
    .await?;

    // Convert DateTime<Utc> to epoch seconds for JSON response
    let result: Vec<Value> = locations
        .into_iter()
        .map(|l| {
            json!({
                "device": l.device,
                "tst": l.tst.timestamp(),
                "lat": l.lat,
                "lon": l.lon,
                "batt": l.batt,
                "tid": l.tid,
            })
        })
        .collect();

    Ok(Json(json!(result)))
}
