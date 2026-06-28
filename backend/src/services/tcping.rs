use serde::Serialize;

use crate::{
    error::AppResult,
    validation::resolve_host,
};

#[derive(Debug, Serialize, Clone)]
pub struct TcpingResultItem {
    pub seq: u32,
    pub connect_ms: Option<f64>,
    pub status: String,
}

#[derive(Debug, Serialize, Clone)]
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
        let item = tcping_once(&addr, seq, timeout_ms).await;
        if let Some(ms) = item.connect_ms {
            rtts.push(ms);
        }
        results.push(item);
    }

    Ok(build_tcping_response(
        host,
        &resolved_ip,
        port,
        count,
        &rtts,
        results,
    ))
}

pub async fn tcping_once(addr: &str, seq: u32, timeout_ms: u64) -> TcpingResultItem {
    let start = std::time::Instant::now();
    let connect_result =
        tokio::time::timeout(std::time::Duration::from_millis(timeout_ms), async {
            tokio::net::TcpStream::connect(addr).await
        })
        .await;

    match connect_result {
        Ok(Ok(_stream)) => {
            let ms = start.elapsed().as_secs_f64() * 1000.0;
            TcpingResultItem {
                seq,
                connect_ms: Some(round_ms(ms)),
                status: "ok".into(),
            }
        }
        Ok(Err(e)) => TcpingResultItem {
            seq,
            connect_ms: None,
            status: format!("error: {e}"),
        },
        Err(_) => TcpingResultItem {
            seq,
            connect_ms: None,
            status: "timeout".into(),
        },
    }
}

pub fn build_tcping_response(
    host: &str,
    resolved_ip: &str,
    port: u16,
    count: u32,
    rtts: &[f64],
    results: Vec<TcpingResultItem>,
) -> TcpingResponse {
    let success = rtts.len() as u32;
    let stats = compute_stats(rtts);
    TcpingResponse {
        host: host.to_string(),
        resolved_ip: resolved_ip.to_string(),
        port,
        sent: count,
        success,
        min_ms: stats.0,
        avg_ms: stats.1,
        max_ms: stats.2,
        results,
    }
}

fn compute_stats(rtts: &[f64]) -> (Option<f64>, Option<f64>, Option<f64>) {
    if rtts.is_empty() {
        return (None, None, None);
    }
    let min = rtts.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = rtts.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let avg = rtts.iter().sum::<f64>() / rtts.len() as f64;
    (Some(round_ms(min)), Some(round_ms(avg)), Some(round_ms(max)))
}

fn round_ms(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}
