use axum::extract::{Query, State};
use axum::Json;
use serde_json::{json, Value};
use sqlx::PgPool;
use std::collections::HashMap;

use crate::errors::AppError;
use crate::models::{
    GeoJsonFeature, GeoJsonFeatureCollection, GeoJsonGeometry, LatestLocation, LatestQuery,
    Location, LocationQuery, LocationResponse, TransitionQuery, TransitionResponse,
    TransitionRow, WaypointQuery, WaypointResponse, WaypointRow,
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
            ORDER BY tst ASC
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
            ORDER BY tst ASC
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
        let mut grouped: HashMap<String, Vec<Location>> = HashMap::new();
        for l in locations {
            grouped.entry(l.device.clone()).or_default().push(l);
        }

        let mut features = Vec::new();

        for (device, device_locations) in &grouped {
            let user_name = device_locations
                .first()
                .map(|l| l.user_name.as_str())
                .unwrap_or("");

            let coords: Vec<[f64; 2]> = device_locations
                .iter()
                .map(|l| [l.lon, l.lat])
                .collect();

            let first_tst = device_locations
                .first()
                .map(|l| l.tst.timestamp())
                .unwrap_or(0);
            let last_tst = device_locations
                .last()
                .map(|l| l.tst.timestamp())
                .unwrap_or(0);

            features.push(GeoJsonFeature {
                feature_type: "Feature".to_string(),
                geometry: GeoJsonGeometry::LineString {
                    coordinates: coords,
                },
                properties: json!({
                    "user": user_name,
                    "device": device,
                    "from_tst": first_tst,
                    "to_tst": last_tst,
                    "count": device_locations.len(),
                }),
            });

            for l in device_locations {
                features.push(GeoJsonFeature {
                    feature_type: "Feature".to_string(),
                    geometry: GeoJsonGeometry::Point {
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
                });
            }
        }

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

pub async fn handle_transitions(
    State(pool): State<PgPool>,
    Query(params): Query<TransitionQuery>,
) -> Result<Json<Value>, AppError> {
    let limit = params.limit.unwrap_or(100).min(1000);

    let transitions = if let Some(ref device) = params.device {
        sqlx::query_as::<_, TransitionRow>(
            r#"
            SELECT id, user_name, device, event, descr, lat, lon, tst, wtst, t, rid, acc, tid
            FROM transitions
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
        sqlx::query_as::<_, TransitionRow>(
            r#"
            SELECT id, user_name, device, event, descr, lat, lon, tst, wtst, t, rid, acc, tid
            FROM transitions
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
        let features: Vec<GeoJsonFeature> = transitions
            .into_iter()
            .map(|t| {
                let (lon, lat) = match (t.lon, t.lat) {
                    (Some(lon), Some(lat)) => (lon, lat),
                    _ => (0.0, 0.0),
                };
                GeoJsonFeature {
                    feature_type: "Feature".to_string(),
                    geometry: GeoJsonGeometry::Point {
                        coordinates: [lon, lat],
                    },
                    properties: json!({
                        "tst": t.tst.timestamp(),
                        "device": t.device,
                        "user": t.user_name,
                        "event": t.event,
                        "desc": t.descr,
                        "wtst": t.wtst.map(|ts| ts.timestamp()),
                        "rid": t.rid,
                        "t": t.t,
                    }),
                }
            })
            .collect();

        Ok(Json(json!(GeoJsonFeatureCollection {
            geojson_type: "FeatureCollection".to_string(),
            features,
        })))
    } else {
        let responses: Vec<TransitionResponse> =
            transitions.into_iter().map(Into::into).collect();
        Ok(Json(json!(responses)))
    }
}

pub async fn handle_waypoints(
    State(pool): State<PgPool>,
    Query(params): Query<WaypointQuery>,
) -> Result<Json<Value>, AppError> {
    let waypoints = if let Some(ref device) = params.device {
        sqlx::query_as::<_, WaypointRow>(
            r#"
            SELECT id, user_name, device, descr, lat, lon, rad, tst, rid, uuid, major, minor
            FROM waypoints
            WHERE user_name = $1 AND device = $2
            ORDER BY descr
            "#,
        )
        .bind(&params.user)
        .bind(device)
        .fetch_all(&pool)
        .await?
    } else {
        sqlx::query_as::<_, WaypointRow>(
            r#"
            SELECT id, user_name, device, descr, lat, lon, rad, tst, rid, uuid, major, minor
            FROM waypoints
            WHERE user_name = $1
            ORDER BY device, descr
            "#,
        )
        .bind(&params.user)
        .fetch_all(&pool)
        .await?
    };

    let responses: Vec<WaypointResponse> = waypoints.into_iter().map(Into::into).collect();
    Ok(Json(json!(responses)))
}
