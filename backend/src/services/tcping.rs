use serde::{Deserialize, Serialize};

use crate::{
    error::{AppError, AppResult},
    validation::resolve_host,
};

#[derive(Debug, Serialize)]
pub struct TcpingResultItem {
    pub seq: u32,
    pub connect_ms: Option<f64>,
    pub status: String,
}

#[derive(Debug, Serialize)]
pub struct TcpingResponse {
    pub host: String,
    pub resolved_ip: String,
    pub port: u16,
    pub sent: u32,
    pub success: u32,
    pub min_ms: Option<f64>,
    pub avg_ms: Option<f64>,
    pub max_ms: Option<f64>,
    pub results: Vec<TcpingResultItem>,
}

pub async fn run_tcping(
    host: &str,
    port: u16,
    count: u32,
    timeout_ms: u64,
) -> AppResult<TcpingResponse> {
    let resolved_ip = resolve_host(host)?;
    let addr = format!("{resolved_ip}:{port}");

    let mut results = Vec::with_capacity(count as usize);
    let mut rtts = Vec::new();

    for seq in 1..=count {
        let start = std::time::Instant::now();
        let connect_result =
            tokio::time::timeout(std::time::Duration::from_millis(timeout_ms), async {
                tokio::net::TcpStream::connect(&addr).await
            })
            .await;

        match connect_result {
            Ok(Ok(_stream)) => {
                let ms = start.elapsed().as_secs_f64() * 1000.0;
                rtts.push(ms);
                results.push(TcpingResultItem {
                    seq,
                    connect_ms: Some((ms * 10.0).round() / 10.0),
                    status: "ok".into(),
                });
            }
            Ok(Err(e)) => {
                results.push(TcpingResultItem {
                    seq,
                    connect_ms: None,
                    status: format!("error: {e}"),
                });
            }
            Err(_) => {
                results.push(TcpingResultItem {
                    seq,
                    connect_ms: None,
                    status: "timeout".into(),
                });
            }
        }
    }

    let success = rtts.len() as u32;
    let stats = compute_stats(&rtts);

    Ok(TcpingResponse {
        host: host.to_string(),
        resolved_ip,
        port,
        sent: count,
        success,
        min_ms: stats.0,
        avg_ms: stats.1,
        max_ms: stats.2,
        results,
    })
}

fn compute_stats(rtts: &[f64]) -> (Option<f64>, Option<f64>, Option<f64>) {
    if rtts.is_empty() {
        return (None, None, None);
    }
    let min = rtts.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = rtts.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let avg = rtts.iter().sum::<f64>() / rtts.len() as f64;
    let round = |v: f64| (v * 10.0).round() / 10.0;
    (Some(round(min)), Some(round(avg)), Some(round(max)))
}
