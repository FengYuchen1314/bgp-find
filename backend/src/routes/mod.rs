use std::sync::Arc;

use axum::{
    Json,
    extract::{Query, State},
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};

use crate::{
    error::AppResult,
    services::{bgp, http_timing, ping, stream, tcping},
    validation::{validate_count, validate_host, validate_ip, validate_port, validate_timeout_ms},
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
    #[serde(default = "default_count")]
    count: u32,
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
    20000
}

pub async fn ping_handler(Json(req): Json<PingRequest>) -> AppResult<Json<ping::PingResponse>> {
    let host = validate_host(&req.host)?;
    let count = validate_count(req.count)?;
    let timeout_ms = validate_timeout_ms(req.timeout_ms)?;
    Ok(Json(ping::run_ping(&host, count, timeout_ms).await?))
}

pub async fn ping_stream_handler(
    Json(req): Json<PingRequest>,
) -> AppResult<impl IntoResponse> {
    let (host, count, timeout_ms) =
        stream::prepare_ping_stream(&req.host, req.count, req.timeout_ms)?;
    Ok(stream::ping_stream(host, count, timeout_ms))
}

pub async fn tcping_handler(Json(req): Json<TcpingRequest>) -> AppResult<Json<tcping::TcpingResponse>> {
    let host = validate_host(&req.host)?;
    let port = validate_port(req.port)?;
    let count = validate_count(req.count)?;
    let timeout_ms = validate_timeout_ms(req.timeout_ms)?;
    Ok(Json(tcping::run_tcping(&host, port, count, timeout_ms).await?))
}

pub async fn tcping_stream_handler(
    Json(req): Json<TcpingRequest>,
) -> AppResult<impl IntoResponse> {
    let (host, port, count, timeout_ms) =
        stream::prepare_tcping_stream(&req.host, req.port, req.count, req.timeout_ms)?;
    Ok(stream::tcping_stream(host, port, count, timeout_ms))
}

pub async fn speed_handler(Json(req): Json<SpeedRequest>) -> AppResult<Json<http_timing::SpeedSummary>> {
    let count = validate_count(req.count)?;
    let timeout_ms = validate_timeout_ms(req.timeout_ms)?;
    Ok(Json(
        http_timing::run_speed_batch(&req.url, count, timeout_ms).await?,
    ))
}

pub async fn speed_stream_handler(
    Json(req): Json<SpeedRequest>,
) -> AppResult<impl IntoResponse> {
    let (url, count, timeout_ms) =
        stream::prepare_speed_stream(&req.url, req.count, req.timeout_ms)?;
    Ok(stream::speed_stream(url, count, timeout_ms))
}

pub async fn bgp_info_handler(
    State(state): State<Arc<AppState>>,
    Query(query): Query<BgpQuery>,
) -> AppResult<impl IntoResponse> {
    let ip = validate_ip(&query.ip)?;
    Ok(Json(bgp::fetch_bgp_info(&state.config.bgp_api_base, &ip).await?))
}

pub async fn bgp_route_handler(
    State(state): State<Arc<AppState>>,
    Query(query): Query<BgpQuery>,
) -> AppResult<Json<bgp::BgpRouteResponse>> {
    let ip = validate_ip(&query.ip)?;
    Ok(Json(bgp::fetch_bgp_route(&state.config.bgp_api_base, &ip).await?))
}
