use std::process::Command;
use std::time::{Duration, Instant};

use regex::Regex;
use serde::Serialize;
use surge_ping::{Client, Config, IcmpPacket, PingIdentifier, PingSequence};

use crate::{
    error::{AppError, AppResult},
    validation::resolve_host,
};

#[derive(Debug, Serialize)]
pub struct PingResultItem {
    pub seq: u32,
    pub rtt_ms: Option<f64>,
    pub status: String,
}

#[derive(Debug, Serialize)]
pub struct PingResponse {
    pub host: String,
    pub resolved_ip: String,
    pub sent: u32,
    pub received: u32,
    pub packet_loss_pct: f64,
    pub min_ms: Option<f64>,
    pub avg_ms: Option<f64>,
    pub max_ms: Option<f64>,
    pub method: String,
    pub results: Vec<PingResultItem>,
}

pub async fn run_ping(host: &str, count: u32, timeout_ms: u64) -> AppResult<PingResponse> {
    let resolved_ip = resolve_host(host)?;
    let ip: std::net::IpAddr = resolved_ip
        .parse()
        .map_err(|_| AppError::Internal("解析 IP 失败".into()))?;

    match run_surge_ping(ip, count, timeout_ms).await {
        Ok(resp) => Ok(PingResponse {
            host: host.to_string(),
            resolved_ip,
            method: "icmp".into(),
            ..resp
        }),
        Err(_) => {
            let resp = run_system_ping(host, count, timeout_ms).await?;
            Ok(PingResponse {
                host: host.to_string(),
                resolved_ip,
                method: "system".into(),
                ..resp
            })
        }
    }
}

async fn run_surge_ping(
    ip: std::net::IpAddr,
    count: u32,
    timeout_ms: u64,
) -> AppResult<PingResponse> {
    let config = Config::default();
    let client = Client::new(&config).map_err(|e| AppError::Internal(e.to_string()))?;
    let mut pinger = client
        .pinger(ip, PingIdentifier(rand_seq()))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let timeout = Duration::from_millis(timeout_ms);
    let mut results = Vec::with_capacity(count as usize);
    let mut rtts = Vec::new();

    for seq in 0..count {
        let start = Instant::now();
        match pinger
            .ping(PingSequence(seq as u16), &timeout)
            .await
        {
            Ok((IcmpPacket::V4(_), _)) | Ok((IcmpPacket::V6(_), _)) => {
                let ms = start.elapsed().as_secs_f64() * 1000.0;
                rtts.push(ms);
                results.push(PingResultItem {
                    seq: seq + 1,
                    rtt_ms: Some(round_ms(ms)),
                    status: "ok".into(),
                });
            }
            Ok(_) => {
                results.push(PingResultItem {
                    seq: seq + 1,
                    rtt_ms: None,
                    status: "unexpected".into(),
                });
            }
            Err(e) => {
                results.push(PingResultItem {
                    seq: seq + 1,
                    rtt_ms: None,
                    status: format!("error: {e}"),
                });
            }
        }
    }

    Ok(build_response(count, &rtts, results))
}

async fn run_system_ping(host: &str, count: u32, timeout_ms: u64) -> AppResult<PingResponse> {
    let timeout_sec = ((timeout_ms + 999) / 1000).max(1);
    let output = if cfg!(windows) {
        Command::new("ping")
            .args([
                "-n",
                &count.to_string(),
                "-w",
                &(timeout_ms).to_string(),
                host,
            ])
            .output()
    } else {
        Command::new("ping")
            .args([
                "-c",
                &count.to_string(),
                "-W",
                &timeout_sec.to_string(),
                host,
            ])
            .output()
    }
    .map_err(|e| AppError::Internal(format!("无法执行 ping 命令: {e}")))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() && stdout.trim().is_empty() {
        return Err(AppError::Internal(format!(
            "ping 失败: {}",
            if stderr.is_empty() {
                "未知错误".into()
            } else {
                stderr.to_string()
            }
        )));
    }

    parse_system_ping_output(&stdout, count)
}

fn parse_system_ping_output(output: &str, count: u32) -> AppResult<PingResponse> {
    let time_re = Regex::new(r"(?i)(?:time[=<])([\d.]+)\s*ms").unwrap();
    let mut results = Vec::new();
    let mut rtts = Vec::new();

    for cap in time_re.captures_iter(output) {
        if let Some(ms_str) = cap.get(1) {
            if let Ok(ms) = ms_str.as_str().parse::<f64>() {
                let seq = results.len() as u32 + 1;
                rtts.push(ms);
                results.push(PingResultItem {
                    seq,
                    rtt_ms: Some(round_ms(ms)),
                    status: "ok".into(),
                });
            }
        }
    }

    while results.len() < count as usize {
        results.push(PingResultItem {
            seq: results.len() as u32 + 1,
            rtt_ms: None,
            status: if results.is_empty() && output.contains("timed out") {
                "timeout".into()
            } else if results.is_empty() {
                "unreachable".into()
            } else {
                "timeout".into()
            },
        });
    }

    if results.iter().all(|r| r.rtt_ms.is_none()) {
        return Err(AppError::Internal(
            "ICMP ping 不可用，请尝试以管理员运行或使用 TCPing".into(),
        ));
    }

    Ok(build_response(count, &rtts, results))
}

fn build_response(count: u32, rtts: &[f64], results: Vec<PingResultItem>) -> PingResponse {
    let received = rtts.len() as u32;
    let loss = if count == 0 {
        0.0
    } else {
        ((count - received) as f64 / count as f64) * 100.0
    };
    let stats = compute_stats(rtts);
    PingResponse {
        host: String::new(),
        resolved_ip: String::new(),
        sent: count,
        received,
        packet_loss_pct: (loss * 10.0).round() / 10.0,
        min_ms: stats.0,
        avg_ms: stats.1,
        max_ms: stats.2,
        method: String::new(),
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

fn rand_seq() -> u16 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| (d.subsec_nanos() % 60000) as u16)
        .unwrap_or(1)
}
