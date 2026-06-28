use std::sync::Arc;

use axum::{
    Json,
    extract::{Query, State},
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};

use crate::{
    error::AppResult,
    services::{bgp, http_timing, ping, tcping},
    validation::{validate_count, validate_host, validate_ip, validate_port, validate_timeout_ms, validate_url},
    AppState,
};

#[derive(Serialize)]
pub struct HealthResponse {
    status: &'static str,
}

pub async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

#[derive(Deserialize)]
pub struct PingRequest {
    host: String,
    #[serde(default = "default_count")]
    count: u32,
    #[serde(default = "default_timeout")]
    timeout_ms: u64,
}

#[derive(Deserialize)]
pub struct TcpingRequest {
    host: String,
    port: u16,
    #[serde(default = "default_count")]
    count: u32,
    #[serde(default = "default_timeout")]
    timeout_ms: u64,
}

#[derive(Deserialize)]
pub struct SpeedRequest {
    url: String,
    #[serde(default = "default_speed_timeout")]
    timeout_ms: u64,
}

#[derive(Deserialize)]
pub struct BgpQuery {
    ip: String,
}

fn default_count() -> u32 {
    4
}

fn default_timeout() -> u64 {
    3000
}

fn default_speed_timeout() -> u64 {
    10000
}

pub async fn ping_handler(
    Json(req): Json<PingRequest>,
) -> AppResult<Json<ping::PingResponse>> {
    let host = validate_host(&req.host)?;
    let count = validate_count(req.count)?;
    let timeout_ms = validate_timeout_ms(req.timeout_ms)?;
    let result = ping::run_ping(&host, count, timeout_ms).await?;
    Ok(Json(result))
}

pub async fn tcping_handler(
    Json(req): Json<TcpingRequest>,
) -> AppResult<Json<tcping::TcpingResponse>> {
    let host = validate_host(&req.host)?;
    let port = validate_port(req.port)?;
    let count = validate_count(req.count)?;
    let timeout_ms = validate_timeout_ms(req.timeout_ms)?;
    let result = tcping::run_tcping(&host, port, count, timeout_ms).await?;
    Ok(Json(result))
}

pub async fn speed_handler(
    Json(req): Json<SpeedRequest>,
) -> AppResult<Json<http_timing::SpeedResponse>> {
    let url = validate_url(&req.url)?;
    let timeout_ms = validate_timeout_ms(req.timeout_ms)?;
    let result = http_timing::run_speed_test(&url, timeout_ms).await?;
    Ok(Json(result))
}

pub async fn bgp_info_handler(
    State(state): State<Arc<AppState>>,
    Query(query): Query<BgpQuery>,
) -> AppResult<impl IntoResponse> {
    let ip = validate_ip(&query.ip)?;
    let result = bgp::fetch_bgp_info(&state.config.bgp_api_base, &ip).await?;
    Ok(Json(result))
}

pub async fn bgp_route_handler(
    State(state): State<Arc<AppState>>,
    Query(query): Query<BgpQuery>,
) -> AppResult<Json<bgp::BgpRouteResponse>> {
    let ip = validate_ip(&query.ip)?;
    let result = bgp::fetch_bgp_route(&state.config.bgp_api_base, &ip).await?;
    Ok(Json(result))
}
