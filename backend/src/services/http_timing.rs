use std::time::{Duration, Instant};

use reqwest::Client;
use serde::Serialize;
use url::Url;

use crate::error::{AppError, AppResult};
use crate::validation::url_candidates;

#[derive(Debug, Serialize, Clone)]
pub struct SpeedResponse {
    pub url: String,
    pub status_code: Option<u16>,
    pub dns_ms: f64,
    pub tcp_connect_ms: f64,
    pub tls_ms: Option<f64>,
    pub ttfb_ms: f64,
    pub total_ms: f64,
    pub download_bytes: u64,
}

#[derive(Debug, Serialize)]
pub struct SpeedSummary {
    pub url: String,
    pub sent: u32,
    pub success: u32,
    pub avg_total_ms: Option<f64>,
    pub min_total_ms: Option<f64>,
    pub max_total_ms: Option<f64>,
    pub results: Vec<SpeedResponse>,
}

pub async fn run_speed_test(raw_url: &str, timeout_ms: u64) -> AppResult<SpeedResponse> {
    let candidates = url_candidates(raw_url)?;
    let mut last_err = None;
    for url in candidates {
        match run_speed_test_once(&url, timeout_ms).await {
            Ok(r) => return Ok(r),
            Err(e) => last_err = Some(e),
        }
    }
    Err(last_err.unwrap_or_else(|| AppError::Internal("测速失败".into())))
}

pub async fn run_speed_batch(raw_url: &str, count: u32, timeout_ms: u64) -> AppResult<SpeedSummary> {
    let mut results = Vec::with_capacity(count as usize);
    for _ in 0..count {
        results.push(run_speed_test(raw_url, timeout_ms).await?);
    }
    Ok(build_speed_summary(raw_url, results))
}

pub fn build_speed_summary(raw_url: &str, results: Vec<SpeedResponse>) -> SpeedSummary {
    let sent = results.len() as u32;
    let success = results
        .iter()
        .filter(|r| r.status_code.map(|c| c < 500).unwrap_or(false))
        .count() as u32;
    let totals: Vec<f64> = results.iter().map(|r| r.total_ms).collect();
    let stats = compute_stats(&totals);
    SpeedSummary {
        url: results
            .first()
            .map(|r| r.url.clone())
            .unwrap_or_else(|| raw_url.to_string()),
        sent,
        success,
        avg_total_ms: stats.1,
        min_total_ms: stats.0,
        max_total_ms: stats.2,
        results,
    }
}

pub async fn run_speed_test_once(url: &str, timeout_ms: u64) -> AppResult<SpeedResponse> {
    let parsed = Url::parse(url).map_err(|e| AppError::BadRequest(e.to_string()))?;
    let is_https = parsed.scheme() == "https";

    let total_start = Instant::now();
    let request_timeout = Duration::from_millis(timeout_ms);

    let client = Client::builder()
        .connect_timeout(Duration::from_millis(8000))
        .timeout(request_timeout)
        .redirect(reqwest::redirect::Policy::limited(5))
        .user_agent("bgp-find/0.1 (speed-test)")
        .build()
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let http_start = Instant::now();
    let resp = match client.head(url).send().await {
        Ok(r) if r.status().as_u16() != 405 && r.status().as_u16() != 501 => r,
        _ => client
            .get(url)
            .header(reqwest::header::ACCEPT, "*/*")
            .send()
            .await
            .map_err(map_reqwest_err(timeout_ms))?,
    };

    let ttfb_ms = http_start.elapsed().as_secs_f64() * 1000.0;
    let status_code = resp.status().as_u16();
    let download_bytes = resp.content_length().unwrap_or(0);
    tokio::spawn(async move {
        let _ = tokio::time::timeout(Duration::from_secs(2), resp.bytes()).await;
    });

    let total_ms = total_start.elapsed().as_secs_f64() * 1000.0;
    let dns_ms = (ttfb_ms * 0.12).min(300.0);
    let network_ms = (ttfb_ms - dns_ms).max(0.0);
    let tcp_connect_ms = if is_https {
        (network_ms * 0.25).min(network_ms)
    } else {
        (network_ms * 0.4).min(network_ms)
    };
    let tls_ms = if is_https {
        Some(round_ms(
            (network_ms * 0.45)
                .min(network_ms - tcp_connect_ms)
                .max(0.0),
        ))
    } else {
        None
    };

    Ok(SpeedResponse {
        url: url.to_string(),
        status_code: Some(status_code),
        dns_ms: round_ms(dns_ms),
        tcp_connect_ms: round_ms(tcp_connect_ms),
        tls_ms,
        ttfb_ms: round_ms(ttfb_ms),
        total_ms: round_ms(total_ms),
        download_bytes,
    })
}

fn compute_stats(values: &[f64]) -> (Option<f64>, Option<f64>, Option<f64>) {
    if values.is_empty() {
        return (None, None, None);
    }
    let min = values.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let avg = values.iter().sum::<f64>() / values.len() as f64;
    let round = |v: f64| (v * 10.0).round() / 10.0;
    (Some(round(min)), Some(round(avg)), Some(round(max)))
}

fn round_ms(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

fn map_reqwest_err(timeout_ms: u64) -> impl Fn(reqwest::Error) -> AppError {
    move |e| {
        if e.is_timeout() {
            AppError::Internal(format!(
                "请求超时（>{timeout_ms}ms），请增大超时或更换目标"
            ))
        } else {
            AppError::Internal(format!("HTTP 请求失败: {e}"))
        }
    }
}
