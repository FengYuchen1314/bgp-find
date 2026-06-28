use std::collections::{HashMap, HashSet};

use reqwest::Client;
use regex::Regex;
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
    pub graph: BgpGraph,
    pub origins: Vec<String>,
    pub tier1_isps: Vec<String>,
    pub paths: Vec<String>,
    pub nodes: Vec<BgpNode>,
}

#[derive(Debug, Serialize, Default, Clone)]
pub struct BgpGraph {
    pub nodes: Vec<BgpNode>,
    pub edges: Vec<BgpEdge>,
    pub origin_asn: Option<String>,
}

#[derive(Debug, Serialize, Clone)]
pub struct BgpEdge {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Serialize, Clone)]
pub struct BgpNode {
    pub id: String,
    pub asn: u32,
    pub vendor: String,
    pub label: String,
    pub is_origin: bool,
    pub is_tier1: bool,
    pub role: String,
}

const TIER1_KEYWORDS: &[&str] = &[
    "NTT", "Cogent", "Lumen", "TATA", "Arelion", "GTT", "Telxius", "Orange", "Zayo", "AT&T",
    "PCCW", "Sparkle", "DTAG", "Vodafone", "Level3", "Telia", "Liberty",
];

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
    let route = fetch_bgp_route(base, ip).await.ok();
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

    let origin_asn = route.as_ref().map(|r| format!("AS{}", r.asn));
    let mut parsed = if content_type.contains("json") {
        serde_json::from_str::<Value>(&body)
            .map(|v| parse_json_info(&v))
            .unwrap_or_else(|_| parse_dot_info(&body, origin_asn.clone()))
    } else {
        parse_dot_info(&body, origin_asn.clone())
    };

    if parsed.graph.origin_asn.is_none() {
        parsed.graph.origin_asn = origin_asn;
    }

    Ok(BgpInfoResponse {
        ip: ip.to_string(),
        parsed,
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

fn parse_dot_info(text: &str, origin_asn: Option<String>) -> BgpInfoParsed {
    let mut parsed = BgpInfoParsed::default();
    let mut node_map: HashMap<String, String> = HashMap::new();
    let mut edges: Vec<BgpEdge> = Vec::new();
    let mut edge_set: HashSet<(String, String)> = HashSet::new();

    let node_re = Regex::new(r#""(AS\d+)"\s*\[label="([^"]+)"\]"#).unwrap();
    let edge_comment_re = Regex::new(r"<!--\s*(AS\d+).*?(AS\d+)\s*-->").unwrap();
    let edge_re = Regex::new(r#""(AS\d+)"\s*->\s*"(AS\d+)""#).unwrap();

    for cap in node_re.captures_iter(text) {
        if let (Some(id), Some(label)) = (cap.get(1), cap.get(2)) {
            node_map.insert(id.as_str().to_string(), label.as_str().to_string());
        }
    }

    for cap in edge_comment_re.captures_iter(text) {
        if let (Some(a), Some(b)) = (cap.get(1), cap.get(2)) {
            let from = a.as_str().to_string();
            let to = b.as_str().to_string();
            if edge_set.insert((from.clone(), to.clone())) {
                edges.push(BgpEdge { from, to });
            }
        }
    }

    for cap in edge_re.captures_iter(text) {
        if let (Some(a), Some(b)) = (cap.get(1), cap.get(2)) {
            let from = a.as_str().to_string();
            let to = b.as_str().to_string();
            if edge_set.insert((from.clone(), to.clone())) {
                edges.push(BgpEdge { from, to });
            }
        }
    }

    let origin_id = origin_asn.clone().or_else(|| {
        edges
            .iter()
            .map(|e| e.from.clone())
            .fold(HashMap::new(), |mut acc, id| {
                *acc.entry(id).or_insert(0) += 1;
                acc
            })
            .into_iter()
            .max_by_key(|(_, c)| *c)
            .map(|(id, _)| id)
    });

    let mut out_degree: HashMap<String, usize> = HashMap::new();
    let mut in_degree: HashMap<String, usize> = HashMap::new();
    for e in &edges {
        *out_degree.entry(e.from.clone()).or_insert(0) += 1;
        *in_degree.entry(e.to.clone()).or_insert(0) += 1;
        node_map.entry(e.from.clone()).or_insert_with(|| e.from.clone());
        node_map.entry(e.to.clone()).or_insert_with(|| e.to.clone());
    }

    let nodes: Vec<BgpNode> = node_map
        .iter()
        .map(|(id, label)| {
            let asn = parse_asn(id);
            let vendor = extract_vendor(id, label);
            let is_tier1 = is_tier1_vendor(&vendor, label);
            let is_origin = origin_id.as_ref().is_some_and(|o| o == id);
            let role = if is_origin {
                "origin".into()
            } else if is_tier1 {
                "tier1".into()
            } else if out_degree.get(id).copied().unwrap_or(0) > 0 {
                "transit".into()
            } else {
                "peer".into()
            };
            BgpNode {
                id: id.clone(),
                asn,
                vendor,
                label: label.clone(),
                is_origin,
                is_tier1,
                role,
            }
        })
        .collect();

    parsed.paths = edges
        .iter()
        .map(|e| format!("{} → {}", e.from, e.to))
        .collect();
    parsed.paths.sort();

    parsed.origins = nodes
        .iter()
        .filter(|n| n.is_origin)
        .map(|n| format!("{} · {}", n.id, n.vendor))
        .collect();

    parsed.tier1_isps = nodes
        .iter()
        .filter(|n| n.is_tier1)
        .map(|n| format!("{} · {}", n.id, n.vendor))
        .collect();

    parsed.nodes = nodes.clone();
    parsed.graph = BgpGraph {
        nodes,
        edges,
        origin_asn: origin_id,
    };

    parsed
}

fn parse_asn(id: &str) -> u32 {
    id.trim_start_matches("AS")
        .parse()
        .unwrap_or(0)
}

fn extract_vendor(id: &str, label: &str) -> String {
    let trimmed = label.trim();
    if let Some(rest) = trimmed.strip_prefix(id) {
        let rest = rest.trim();
        if !rest.is_empty() {
            return rest.to_string();
        }
    }
    if trimmed.starts_with("AS") && trimmed.len() > id.len() {
        return trimmed[id.len()..].trim().to_string();
    }
    if trimmed == id || trimmed.is_empty() {
        return lookup_vendor_name(parse_asn(id));
    }
    trimmed.to_string()
}

fn lookup_vendor_name(asn: u32) -> String {
    match asn {
        15169 => "Google".into(),
        13335 => "Cloudflare".into(),
        8075 => "Microsoft".into(),
        16509 => "Amazon".into(),
        32934 => "Facebook/Meta".into(),
        20940 => "Akamai".into(),
        1299 => "Arelion (Telia)".into(),
        2914 => "NTT".into(),
        3356 => "Lumen".into(),
        6453 => "TATA".into(),
        174 => "Cogent".into(),
        7018 => "AT&T".into(),
        3257 => "GTT".into(),
        3491 => "PCCW".into(),
        6762 => "Sparkle".into(),
        5511 => "Orange".into(),
        6461 => "Zayo".into(),
        3320 => "Deutsche Telekom".into(),
        6830 => "Liberty Global".into(),
        1273 => "Vodafone".into(),
        12956 => "Telxius".into(),
        _ => "未知厂商".into(),
    }
}

fn is_tier1_vendor(vendor: &str, label: &str) -> bool {
    let combined = format!("{vendor} {label}");
    TIER1_KEYWORDS
        .iter()
        .any(|k| combined.contains(k))
}
