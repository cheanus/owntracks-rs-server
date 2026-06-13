use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Deserialize)]
pub struct OwntracksPayload {
    #[serde(rename = "_type")]
    pub _type: String,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub tst: Option<i64>,
    pub acc: Option<i32>,
    pub alt: Option<i32>,
    pub batt: Option<i32>,
    pub bs: Option<i16>,
    pub cog: Option<i32>,
    pub vel: Option<i32>,
    pub vac: Option<i32>,
    pub tid: Option<String>,
    pub t: Option<String>,
    pub conn: Option<String>,
    pub tag: Option<String>,
    pub inregions: Option<serde_json::Value>,
    pub inrids: Option<serde_json::Value>,
    pub topic: Option<String>,
}

#[derive(Debug, FromRow, Serialize)]
pub struct Location {
    pub id: i64,
    pub user_name: String,
    pub device: String,
    pub tst: DateTime<Utc>,
    pub lat: f64,
    pub lon: f64,
    pub acc: Option<i32>,
    pub alt: Option<i32>,
    pub batt: Option<i32>,
    pub bs: Option<i16>,
    pub cog: Option<i32>,
    pub vel: Option<i32>,
    pub vac: Option<i32>,
    pub tid: Option<String>,
    pub t: Option<String>,
    pub conn: Option<String>,
    pub tag: Option<String>,
    pub inregions: Option<serde_json::Value>,
    pub inrids: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct LocationResponse {
    pub id: i64,
    pub user: String,
    pub device: String,
    pub tst: i64,
    pub lat: f64,
    pub lon: f64,
    pub acc: Option<i32>,
    pub alt: Option<i32>,
    pub batt: Option<i32>,
    pub cog: Option<i32>,
    pub vel: Option<i32>,
    pub tid: Option<String>,
    pub t: Option<String>,
    pub conn: Option<String>,
}

impl From<Location> for LocationResponse {
    fn from(l: Location) -> Self {
        LocationResponse {
            id: l.id,
            user: l.user_name,
            device: l.device,
            tst: l.tst.timestamp(),
            lat: l.lat,
            lon: l.lon,
            acc: l.acc,
            alt: l.alt,
            batt: l.batt,
            cog: l.cog,
            vel: l.vel,
            tid: l.tid,
            t: l.t,
            conn: l.conn,
        }
    }
}

#[derive(Debug, Serialize, FromRow)]
pub struct LatestLocation {
    pub device: String,
    pub tst: DateTime<Utc>,
    pub lat: f64,
    pub lon: f64,
    pub batt: Option<i32>,
    pub tid: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct GeoJsonFeatureCollection {
    #[serde(rename = "type")]
    pub geojson_type: String,
    pub features: Vec<GeoJsonFeature>,
}

#[derive(Debug, Serialize)]
pub struct GeoJsonFeature {
    #[serde(rename = "type")]
    pub feature_type: String,
    pub geometry: GeoJsonGeometry,
    pub properties: serde_json::Value,
}

#[derive(Debug, Serialize)]
#[serde(tag = "type")]
pub enum GeoJsonGeometry {
    Point { coordinates: [f64; 2] },
    LineString { coordinates: Vec<[f64; 2]> },
}

#[derive(Debug, Deserialize)]
pub struct LocationQuery {
    pub user: String,
    pub device: Option<String>,
    pub from: Option<i64>,
    pub to: Option<i64>,
    pub limit: Option<i64>,
    pub format: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct LatestQuery {
    pub user: String,
}

#[derive(Debug, Deserialize)]
pub struct TransitionPayload {
    #[serde(rename = "_type")]
    pub _type: String,
    pub event: Option<String>,
    pub desc: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub tst: Option<i64>,
    pub wtst: Option<i64>,
    pub t: Option<String>,
    pub rid: Option<String>,
    pub acc: Option<i32>,
    pub tid: Option<String>,
    pub topic: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct WaypointPayload {
    #[serde(rename = "_type")]
    pub _type: String,
    pub desc: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub rad: Option<i32>,
    pub tst: Option<i64>,
    pub rid: Option<String>,
    pub uuid: Option<String>,
    pub major: Option<i32>,
    pub minor: Option<i32>,
    pub topic: Option<String>,
}

#[derive(Debug, FromRow, Serialize)]
pub struct TransitionRow {
    pub id: i64,
    pub user_name: String,
    pub device: String,
    pub event: String,
    pub descr: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub tst: DateTime<Utc>,
    pub wtst: Option<DateTime<Utc>>,
    pub t: Option<String>,
    pub rid: Option<String>,
    pub acc: Option<i32>,
    pub tid: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TransitionResponse {
    pub id: i64,
    pub user: String,
    pub device: String,
    pub event: String,
    pub desc: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub tst: i64,
    pub wtst: Option<i64>,
    pub t: Option<String>,
    pub rid: Option<String>,
    pub acc: Option<i32>,
    pub tid: Option<String>,
}

impl From<TransitionRow> for TransitionResponse {
    fn from(t: TransitionRow) -> Self {
        TransitionResponse {
            id: t.id,
            user: t.user_name,
            device: t.device,
            event: t.event,
            desc: t.descr,
            lat: t.lat,
            lon: t.lon,
            tst: t.tst.timestamp(),
            wtst: t.wtst.map(|ts| ts.timestamp()),
            t: t.t,
            rid: t.rid,
            acc: t.acc,
            tid: t.tid,
        }
    }
}

#[derive(Debug, FromRow, Serialize)]
pub struct WaypointRow {
    pub id: i64,
    pub user_name: String,
    pub device: String,
    pub descr: String,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub rad: Option<i32>,
    pub tst: DateTime<Utc>,
    pub rid: Option<String>,
    pub uuid: Option<String>,
    pub major: Option<i32>,
    pub minor: Option<i32>,
}

#[derive(Debug, Serialize)]
pub struct WaypointResponse {
    pub id: i64,
    pub user: String,
    pub device: String,
    pub desc: String,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub rad: Option<i32>,
    pub tst: i64,
    pub rid: Option<String>,
    pub uuid: Option<String>,
    pub major: Option<i32>,
    pub minor: Option<i32>,
}

impl From<WaypointRow> for WaypointResponse {
    fn from(w: WaypointRow) -> Self {
        WaypointResponse {
            id: w.id,
            user: w.user_name,
            device: w.device,
            desc: w.descr,
            lat: w.lat,
            lon: w.lon,
            rad: w.rad,
            tst: w.tst.timestamp(),
            rid: w.rid,
            uuid: w.uuid,
            major: w.major,
            minor: w.minor,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct TransitionQuery {
    pub user: String,
    pub device: Option<String>,
    pub from: Option<i64>,
    pub to: Option<i64>,
    pub limit: Option<i64>,
    pub format: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct WaypointQuery {
    pub user: String,
    pub device: Option<String>,
}
