use std::net::ToSocketAddrs;

use regex::Regex;
use url::Url;

use crate::error::{AppError, AppResult};

const MAX_COUNT: u32 = 20;
const MAX_TIMEOUT_MS: u64 = 30_000;

pub fn validate_host(host: &str) -> AppResult<String> {
    let host = host.trim();
    if host.is_empty() {
        return Err(AppError::BadRequest("host 不能为空".into()));
    }
    if host.len() > 253 {
        return Err(AppError::BadRequest("host 过长".into()));
    }
    let re = Regex::new(r"^[a-zA-Z0-9]([a-zA-Z0-9\-\.]{0,61}[a-zA-Z0-9])?$").unwrap();
    let ip_re = Regex::new(
        r"^(?:(?:25[0-5]|2[0-4]\d|[01]?\d\d?)\.){3}(?:25[0-5]|2[0-4]\d|[01]?\d\d?)$",
    )
    .unwrap();
    if ip_re.is_match(host) || re.is_match(host) || host.contains('.') {
        Ok(host.to_string())
    } else {
        Err(AppError::BadRequest("host 格式无效".into()))
    }
}

pub fn validate_ip(ip: &str) -> AppResult<String> {
    let ip = ip.trim();
    let ip_re = Regex::new(
        r"^(?:(?:25[0-5]|2[0-4]\d|[01]?\d\d?)\.){3}(?:25[0-5]|2[0-4]\d|[01]?\d\d?)$",
    )
    .unwrap();
    if ip_re.is_match(ip) {
        Ok(ip.to_string())
    } else {
        Err(AppError::BadRequest("IP 格式无效，仅支持 IPv4".into()))
    }
}

pub fn validate_port(port: u16) -> AppResult<u16> {
    if port == 0 {
        Err(AppError::BadRequest("port 不能为 0".into()))
    } else {
        Ok(port)
    }
}

pub fn validate_count(count: u32) -> AppResult<u32> {
    if count == 0 {
        return Err(AppError::BadRequest("count 必须大于 0".into()));
    }
    Ok(count.min(MAX_COUNT))
}

pub fn validate_timeout_ms(timeout_ms: u64) -> AppResult<u64> {
    if timeout_ms == 0 {
        return Err(AppError::BadRequest("timeout_ms 必须大于 0".into()));
    }
    Ok(timeout_ms.min(MAX_TIMEOUT_MS))
}

fn is_ipv4(host: &str) -> bool {
    let ip_re = Regex::new(
        r"^(?:(?:25[0-5]|2[0-4]\d|[01]?\d\d?)\.){3}(?:25[0-5]|2[0-4]\d|[01]?\d\d?)$",
    )
    .unwrap();
    ip_re.is_match(host)
}

fn parse_url_with_scheme(raw: &str, scheme: &str) -> AppResult<String> {
    let raw = raw.trim();
    let parsed = Url::parse(&format!("{scheme}://{raw}"))
        .map_err(|_| AppError::BadRequest("url 格式无效".into()))?;
    if parsed.host_str().is_none() {
        return Err(AppError::BadRequest("url 缺少 host".into()));
    }
    Ok(parsed.to_string())
}

/// 生成待尝试的 URL 列表（自动补全协议，支持 http/https 回退）
pub fn url_candidates(raw: &str) -> AppResult<Vec<String>> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Err(AppError::BadRequest("url 不能为空".into()));
    }

    if raw.starts_with("https://") || raw.starts_with("http://") {
        let parsed = Url::parse(raw).map_err(|_| AppError::BadRequest("url 格式无效".into()))?;
        if parsed.host_str().is_none() {
            return Err(AppError::BadRequest("url 缺少 host".into()));
        }
        return Ok(vec![parsed.to_string()]);
    }

    let host_part = raw.split('/').next().unwrap_or(raw).split(':').next().unwrap_or(raw);

    if is_ipv4(host_part) {
        return Ok(vec![
            parse_url_with_scheme(raw, "http")?,
            parse_url_with_scheme(raw, "https")?,
        ]);
    }

    Ok(vec![
        parse_url_with_scheme(raw, "https")?,
        parse_url_with_scheme(raw, "http")?,
    ])
}

pub fn validate_url(raw: &str) -> AppResult<String> {
    url_candidates(raw)?
        .into_iter()
        .next()
        .ok_or_else(|| AppError::BadRequest("url 无效".into()))
}

pub fn resolve_host(host: &str) -> AppResult<String> {
    let host = validate_host(host)?;
    if validate_ip(&host).is_ok() {
        return Ok(host);
    }
    let addr = format!("{host}:0")
        .to_socket_addrs()
        .map_err(|e| AppError::BadRequest(format!("无法解析 host: {e}")))?
        .next()
        .ok_or_else(|| AppError::BadRequest("无法解析 host".into()))?;
    Ok(addr.ip().to_string())
}
