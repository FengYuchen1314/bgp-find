use std::process::Command;
use std::time::Duration;

use regex::Regex;
use serde::Serialize;
use surge_ping::{Client, Config, PingIdentifier, PingSequence};

use crate::{
    error::{AppError, AppResult},
    validation::resolve_host,
};

#[derive(Debug, Serialize, Clone)]
pub struct PingResultItem {
    pub seq: u32,
    pub rtt_ms: Option<f64>,
    pub status: String,
}

#[derive(Debug, Serialize, Clone)]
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

enum PingBackend {
    Surge {
        pinger: surge_ping::Pinger,
    },
    System {
        host: String,
    },
}

pub struct PingSession {
    backend: PingBackend,
    pub host: String,
    pub resolved_ip: String,
    pub method: String,
    timeout_ms: u64,
}

impl PingSession {
    pub async fn new(host: &str, timeout_ms: u64) -> AppResult<Self> {
        let resolved_ip = resolve_host(host)?;
        let ip: std::net::IpAddr = resolved_ip
            .parse()
            .map_err(|_| AppError::Internal("解析 IP 失败".into()))?;

        match try_surge_session(ip, timeout_ms).await {
            Ok(pinger) => Ok(Self {
                backend: PingBackend::Surge { pinger },
                host: host.to_string(),
                resolved_ip,
                method: "icmp".into(),
                timeout_ms,
            }),
            Err(_) => Ok(Self {
                backend: PingBackend::System {
                    host: host.to_string(),
                },
                host: host.to_string(),
                resolved_ip,
                method: "system".into(),
                timeout_ms,
            }),
        }
    }

    pub async fn ping_once(&mut self, seq: u32) -> PingResultItem {
        match &mut self.backend {
            PingBackend::Surge { pinger } => surge_ping_once(pinger, seq).await,
            PingBackend::System { host } => system_ping_once(host, seq, self.timeout_ms).await,
        }
    }
}

pub async fn run_ping(host: &str, count: u32, timeout_ms: u64) -> AppResult<PingResponse> {
    let mut session = PingSession::new(host, timeout_ms).await?;
    let mut results = Vec::with_capacity(count as usize);
    let mut rtts = Vec::new();

    for seq in 1..=count {
        let item = session.ping_once(seq).await;
        if let Some(ms) = item.rtt_ms {
            rtts.push(ms);
        }
        results.push(item);
    }

    Ok(build_ping_response(
        &session.host,
        &session.resolved_ip,
        count,
        &rtts,
        results,
        session.method,
    ))
}

pub fn build_ping_response(
    host: &str,
    resolved_ip: &str,
    count: u32,
    rtts: &[f64],
    results: Vec<PingResultItem>,
    method: String,
) -> PingResponse {
    let received = rtts.len() as u32;
    let loss = if count == 0 {
        0.0
    } else {
        ((count - received) as f64 / count as f64) * 100.0
    };
    let stats = compute_stats(rtts);
    PingResponse {
        host: host.to_string(),
        resolved_ip: resolved_ip.to_string(),
        sent: count,
        received,
        packet_loss_pct: (loss * 10.0).round() / 10.0,
        min_ms: stats.0,
        avg_ms: stats.1,
        max_ms: stats.2,
        method,
        results,
    }
}

async fn try_surge_session(ip: std::net::IpAddr, timeout_ms: u64) -> AppResult<surge_ping::Pinger> {
    let config = Config::default();
    let client = Client::new(&config).map_err(|e| AppError::Internal(e.to_string()))?;
    let mut pinger = client.pinger(ip, PingIdentifier(rand_seq())).await;
    pinger.timeout(Duration::from_millis(timeout_ms));
    Ok(pinger)
}

async fn surge_ping_once(pinger: &mut surge_ping::Pinger, seq: u32) -> PingResultItem {
    match pinger.ping(PingSequence((seq - 1) as u16), &[]).await {
        Ok((_, rtt)) => {
            let ms = rtt.as_secs_f64() * 1000.0;
            PingResultItem {
                seq,
                rtt_ms: Some(round_ms(ms)),
                status: "ok".into(),
            }
        }
        Err(e) => PingResultItem {
            seq,
            rtt_ms: None,
            status: format!("error: {e}"),
        },
    }
}

async fn system_ping_once(host: &str, seq: u32, timeout_ms: u64) -> PingResultItem {
    let output = if cfg!(windows) {
        Command::new("ping")
            .args(["-n", "1", "-w", &timeout_ms.to_string(), host])
            .output()
    } else {
        let timeout_sec = ((timeout_ms + 999) / 1000).max(1);
        Command::new("ping")
            .args(["-c", "1", "-W", &timeout_sec.to_string(), host])
            .output()
    };

    match output {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let time_re = Regex::new(r"(?i)(?:time[=<])([\d.]+)\s*ms").unwrap();
            if let Some(cap) = time_re.captures(&stdout) {
                if let Some(ms_str) = cap.get(1) {
                    if let Ok(ms) = ms_str.as_str().parse::<f64>() {
                        return PingResultItem {
                            seq,
                            rtt_ms: Some(round_ms(ms)),
                            status: "ok".into(),
                        };
                    }
                }
            }
            PingResultItem {
                seq,
                rtt_ms: None,
                status: if stdout.contains("timed out") {
                    "timeout".into()
                } else {
                    "unreachable".into()
                },
            }
        }
        Err(e) => PingResultItem {
            seq,
            rtt_ms: None,
            status: format!("error: {e}"),
        },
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
