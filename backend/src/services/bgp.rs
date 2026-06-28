use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{AppError, AppResult};

#[derive(Debug, Serialize, Deserialize)]
pub struct BgpRouteResponse {
    pub cidr: String,
    pub asn: String,
}

#[derive(Debug, Serialize)]
pub struct BgpInfoResponse {
    pub ip: String,
    pub raw: String,
    pub parsed: BgpInfoParsed,
}

#[derive(Debug, Serialize, Default)]
pub struct BgpInfoParsed {
    pub origins: Vec<String>,
    pub tier1_isps: Vec<String>,
    pub paths: Vec<String>,
}

pub async fn fetch_bgp_route(base: &str, ip: &str) -> AppResult<BgpRouteResponse> {
    let url = format!("{base}/bgp_route?ip={ip}");
    let client = Client::new();
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| AppError::Upstream(format!("请求失败: {e}")))?;

    if !resp.status().is_success() {
        return Err(AppError::Upstream(format!(
            "上游返回 {}",
            resp.status()
        )));
    }

    resp.json::<BgpRouteResponse>()
        .await
        .map_err(|e| AppError::Upstream(format!("解析响应失败: {e}")))
}

pub async fn fetch_bgp_info(base: &str, ip: &str) -> AppResult<BgpInfoResponse> {
    let url = format!("{base}/bgp_info?ip={ip}");
    let client = Client::new();
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| AppError::Upstream(format!("请求失败: {e}")))?;

    if !resp.status().is_success() {
        return Err(AppError::Upstream(format!(
            "上游返回 {}",
            resp.status()
        )));
    }

    let content_type = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();

    let body = resp
        .text()
        .await
        .map_err(|e| AppError::Upstream(format!("读取响应失败: {e}")))?;

    if content_type.contains("json") {
        if let Ok(v) = serde_json::from_str::<Value>(&body) {
            return Ok(BgpInfoResponse {
                ip: ip.to_string(),
                raw: body,
                parsed: parse_json_info(&v),
            });
        }
    }

    Ok(BgpInfoResponse {
        ip: ip.to_string(),
        parsed: parse_text_info(&body),
        raw: body,
    })
}

fn parse_json_info(v: &Value) -> BgpInfoParsed {
    let mut parsed = BgpInfoParsed::default();
    if let Some(origins) = v.get("origins").and_then(|o| o.as_array()) {
        parsed.origins = origins
            .iter()
            .filter_map(|x| x.as_str().map(String::from))
            .collect();
    }
    if let Some(paths) = v.get("paths").and_then(|o| o.as_array()) {
        parsed.paths = paths
            .iter()
            .filter_map(|x| x.as_str().map(String::from))
            .collect();
    }
    parsed
}

fn parse_text_info(text: &str) -> BgpInfoParsed {
    let mut parsed = BgpInfoParsed::default();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if line.contains("->") {
            parsed.paths.push(line.to_string());
        } else if line.starts_with("AS") && line.len() < 80 {
            if parsed.origins.len() < 5 && !parsed.origins.contains(&line.to_string()) {
                parsed.origins.push(line.to_string());
            } else if parsed.tier1_isps.len() < 20 {
                parsed.tier1_isps.push(line.to_string());
            }
        }
    }
    parsed
}
