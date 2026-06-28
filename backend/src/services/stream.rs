use std::convert::Infallible;
use std::time::Duration;

use async_stream::stream;
use axum::response::sse::{Event, KeepAlive, Sse};
use futures::stream::Stream;
use serde_json::json;

use crate::{
    services::{http_timing, ping, tcping},
    validation::{url_candidates, validate_count, validate_host, validate_port, validate_timeout_ms},
};

pub fn ping_stream(
    host: String,
    count: u32,
    timeout_ms: u64,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let s = stream! {
        let mut session = match ping::PingSession::new(&host, timeout_ms).await {
            Ok(s) => s,
            Err(e) => {
                if let Ok(ev) = Event::default().event("error").json_data(json!({ "error": e.to_string() })) {
                    yield Ok(ev);
                }
                return;
            }
        };

        let mut results = Vec::with_capacity(count as usize);
        let mut rtts = Vec::new();

        for seq in 1..=count {
            let item = session.ping_once(seq).await;
            if let Some(ms) = item.rtt_ms {
                rtts.push(ms);
            }
            results.push(item.clone());
            if let Ok(ev) = Event::default().event("progress").json_data(json!({
                "type": "progress",
                "seq": seq,
                "total": count,
                "item": item,
            })) {
                yield Ok(ev);
            }
        }

        let summary = ping::build_ping_response(
            &session.host,
            &session.resolved_ip,
            count,
            &rtts,
            results,
            session.method,
        );
        if let Ok(ev) = Event::default().event("done").json_data(json!({
            "type": "done",
            "result": summary,
        })) {
            yield Ok(ev);
        }
    };

    Sse::new(s).keep_alive(KeepAlive::new().interval(Duration::from_secs(15)))
}

pub fn tcping_stream(
    host: String,
    port: u16,
    count: u32,
    timeout_ms: u64,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let s = stream! {
        let resolved = match crate::validation::resolve_host(&host) {
            Ok(ip) => ip,
            Err(e) => {
                if let Ok(ev) = Event::default().event("error").json_data(json!({ "error": e.to_string() })) {
                    yield Ok(ev);
                }
                return;
            }
        };

        let addr = format!("{resolved}:{port}");
        let mut results = Vec::with_capacity(count as usize);
        let mut rtts = Vec::new();

        for seq in 1..=count {
            let item = tcping::tcping_once(&addr, seq, timeout_ms).await;
            if let Some(ms) = item.connect_ms {
                rtts.push(ms);
            }
            results.push(item.clone());
            if let Ok(ev) = Event::default().event("progress").json_data(json!({
                "type": "progress",
                "seq": seq,
                "total": count,
                "item": item,
            })) {
                yield Ok(ev);
            }
        }

        let summary = tcping::build_tcping_response(&host, &resolved, port, count, &rtts, results);
        if let Ok(ev) = Event::default().event("done").json_data(json!({
            "type": "done",
            "result": summary,
        })) {
            yield Ok(ev);
        }
    };

    Sse::new(s).keep_alive(KeepAlive::new().interval(Duration::from_secs(15)))
}

pub fn speed_stream(
    raw_url: String,
    count: u32,
    timeout_ms: u64,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let s = stream! {
        let candidates = match url_candidates(&raw_url) {
            Ok(c) => c,
            Err(e) => {
                if let Ok(ev) = Event::default().event("error").json_data(json!({ "error": e.to_string() })) {
                    yield Ok(ev);
                }
                return;
            }
        };

        let mut results = Vec::with_capacity(count as usize);

        if let Ok(ev) = Event::default().event("start").json_data(json!({
            "type": "start",
            "total": count,
            "candidates": candidates,
        })) {
            yield Ok(ev);
        }

        for seq in 1..=count {
            let mut last_err = None;
            let mut item = None;
            for url in &candidates {
                match http_timing::run_speed_test_once(url, timeout_ms).await {
                    Ok(r) => {
                        item = Some(r);
                        break;
                    }
                    Err(e) => last_err = Some(e),
                }
            }

            match item {
                Some(r) => {
                    results.push(r.clone());
                    if let Ok(ev) = Event::default().event("progress").json_data(json!({
                        "type": "progress",
                        "seq": seq,
                        "total": count,
                        "item": r,
                    })) {
                        yield Ok(ev);
                    }
                }
                None => {
                    let msg = last_err.map(|e| e.to_string()).unwrap_or_else(|| "测速失败".into());
                    if let Ok(ev) = Event::default().event("error").json_data(json!({
                        "type": "error",
                        "seq": seq,
                        "error": msg,
                    })) {
                        yield Ok(ev);
                    }
                }
            }
        }

        let summary = http_timing::build_speed_summary(&raw_url, results);
        if let Ok(ev) = Event::default().event("done").json_data(json!({
            "type": "done",
            "result": summary,
        })) {
            yield Ok(ev);
        }
    };

    Sse::new(s).keep_alive(KeepAlive::new().interval(Duration::from_secs(15)))
}

pub fn prepare_ping_stream(host: &str, count: u32, timeout_ms: u64) -> crate::error::AppResult<(String, u32, u64)> {
    Ok((
        validate_host(host)?,
        validate_count(count)?,
        validate_timeout_ms(timeout_ms)?,
    ))
}

pub fn prepare_tcping_stream(
    host: &str,
    port: u16,
    count: u32,
    timeout_ms: u64,
) -> crate::error::AppResult<(String, u16, u32, u64)> {
    Ok((
        validate_host(host)?,
        validate_port(port)?,
        validate_count(count)?,
        validate_timeout_ms(timeout_ms)?,
    ))
}

pub fn prepare_speed_stream(
    raw_url: &str,
    count: u32,
    timeout_ms: u64,
) -> crate::error::AppResult<(String, u32, u64)> {
    url_candidates(raw_url)?;
    Ok((
        raw_url.trim().to_string(),
        validate_count(count)?,
        validate_timeout_ms(timeout_ms)?,
    ))
}
