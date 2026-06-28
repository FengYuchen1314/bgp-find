use std::io::Read;
use std::net::SocketAddr;
use std::time::Instant;

use hickory_resolver::TokioAsyncResolver;
use reqwest::Client;
use serde::Serialize;
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use url::Url;

use crate::error::{AppError, AppResult};

#[derive(Debug, Serialize)]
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

pub async fn run_speed_test(url: &str, timeout_ms: u64) -> AppResult<SpeedResponse> {
    let parsed = Url::parse(url).map_err(|e| AppError::BadRequest(e.to_string()))?;
    let host = parsed
        .host_str()
        .ok_or_else(|| AppError::BadRequest("url 缺少 host".into()))?
        .to_string();
    let scheme = parsed.scheme();
    let port = parsed.port().unwrap_or(if scheme == "https" { 443 } else { 80 });
    let path = parsed.path();
    let path = if path.is_empty() { "/" } else { path };
    let query = parsed.query().map(|q| format!("?{q}")).unwrap_or_default();
    let request_path = format!("{path}{query}");

    let total_start = Instant::now();

    let dns_start = Instant::now();
    let resolver = TokioAsyncResolver::tokio_from_system_conf()
        .map_err(|e| AppError::Internal(format!("DNS 解析器初始化失败: {e}")))?;
    let lookup = resolver
        .lookup_ip(&host)
        .await
        .map_err(|e| AppError::BadRequest(format!("DNS 解析失败: {e}")))?;
    let dns_ms = dns_start.elapsed().as_secs_f64() * 1000.0;
    let ip = lookup
        .iter()
        .next()
        .ok_or_else(|| AppError::BadRequest("DNS 无结果".into()))?;

    let tcp_start = Instant::now();
    let addr = SocketAddr::new(ip, port);
    let stream = tokio::time::timeout(
        std::time::Duration::from_millis(timeout_ms),
        TcpStream::connect(addr),
    )
    .await
    .map_err(|_| AppError::Internal("TCP 连接超时".into()))?
    .map_err(|e| AppError::Internal(format!("TCP 连接失败: {e}")))?;
    let tcp_connect_ms = tcp_start.elapsed().as_secs_f64() * 1000.0;

    if scheme == "http" {
        let client = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(std::time::Duration::from_millis(timeout_ms))
            .build()
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let ttfb_start = Instant::now();
        let resp = client.get(url).send().await.map_err(|e| {
            AppError::Internal(format!("HTTP 请求失败: {e}"))
        })?;
        let status_code = resp.status().as_u16();
        let mut body = resp.bytes().await.map_err(|e| AppError::Internal(e.to_string()))?;
        let download_bytes = body.len() as u64;
        let ttfb_ms = ttfb_start.elapsed().as_secs_f64() * 1000.0;
        let total_ms = total_start.elapsed().as_secs_f64() * 1000.0;

        return Ok(SpeedResponse {
            url: url.to_string(),
            status_code: Some(status_code),
            dns_ms: round_ms(dns_ms),
            tcp_connect_ms: round_ms(tcp_connect_ms),
            tls_ms: None,
            ttfb_ms: round_ms(ttfb_ms),
            total_ms: round_ms(total_ms),
            download_bytes,
        });
    }

    let tls_start = Instant::now();
    let connector = TlsConnector::from(
        rustls::ClientConfig::builder()
            .with_root_certificates(rustls::RootCertStore {
                roots: webpki_roots::TLS_SERVER_ROOTS.into(),
            })
            .with_no_client_auth(),
    );
    let server_name = rustls::pki_types::ServerName::try_from(host.clone())
        .map_err(|_| AppError::Internal("TLS server name 无效".into()))?;
    let mut tls_stream = connector
        .connect(server_name, stream)
        .await
        .map_err(|e| AppError::Internal(format!("TLS 握手失败: {e}")))?;
    let tls_ms = tls_start.elapsed().as_secs_f64() * 1000.0;

    let request = format!(
        "GET {request_path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\nUser-Agent: bgp-find/0.1\r\nAccept: */*\r\n\r\n"
    );

    let ttfb_start = Instant::now();
    use tokio::io::AsyncWriteExt;
    tls_stream
        .write_all(request.as_bytes())
        .await
        .map_err(|e| AppError::Internal(format!("发送请求失败: {e}")))?;

    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    let mut status_code = None;
    let mut header_done = false;
    let mut download_bytes = 0u64;

    loop {
        let n = tls_stream
            .read(&mut chunk)
            .await
            .map_err(|e| AppError::Internal(format!("读取响应失败: {e}")))?;
        if n == 0 {
            break;
        }
        if !header_done {
            buf.extend_from_slice(&chunk[..n]);
            if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                header_done = true;
                let headers = String::from_utf8_lossy(&buf[..pos]);
                status_code = headers
                    .lines()
                    .next()
                    .and_then(|line| line.split_whitespace().nth(1))
                    .and_then(|code| code.parse().ok());
                download_bytes += (buf.len() - pos - 4) as u64;
            }
        } else {
            download_bytes += n as u64;
        }
    }

    let ttfb_ms = ttfb_start.elapsed().as_secs_f64() * 1000.0;
    let total_ms = total_start.elapsed().as_secs_f64() * 1000.0;

    Ok(SpeedResponse {
        url: url.to_string(),
        status_code,
        dns_ms: round_ms(dns_ms),
        tcp_connect_ms: round_ms(tcp_connect_ms),
        tls_ms: Some(round_ms(tls_ms)),
        ttfb_ms: round_ms(ttfb_ms),
        total_ms: round_ms(total_ms),
        download_bytes,
    })
}

fn round_ms(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}
