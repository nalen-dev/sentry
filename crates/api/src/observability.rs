use std::time::Instant;

use axum::{
    extract::Request,
    http::{HeaderName, HeaderValue},
    middleware::Next,
    response::Response,
};
use chrono::Utc;
use serde_json::json;
use uuid::Uuid;

pub fn extract_real_ip(req: &Request) -> String {
    if let Some(ip) = req
        .headers()
        .get("x-real-ip")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return ip.to_string();
    }
    if let Some(xff) = req
        .headers()
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
    {
        if let Some(first) = xff.split(',').next().map(str::trim).filter(|s| !s.is_empty()) {
            return first.to_string();
        }
    }
    "unknown".to_string()
}

/// App Standard v1 structured NDJSON request logger with X-Request-Id tracing.
pub async fn structured_logger(req: Request, next: Next) -> Response {
    let start = Instant::now();
    let method = req.method().as_str().to_string();
    let path = req.uri().path().to_string();
    let ip = extract_real_ip(&req);

    let req_id = req
        .headers()
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| Uuid::new_v4().to_string());

    let mut res = next.run(req).await;

    if let Ok(val) = HeaderValue::from_str(&req_id) {
        res.headers_mut()
            .insert(HeaderName::from_static("x-request-id"), val);
    }

    let status = res.status().as_u16();
    // Skip noisy 200 OK health probes
    if path == "/health" && status < 400 {
        return res;
    }

    let latency_ms = (start.elapsed().as_micros() as f64) / 1000.0;
    let level = if status >= 500 {
        "error"
    } else if status >= 400 {
        "warn"
    } else {
        "info"
    };

    let record = json!({
        "ts": Utc::now().to_rfc3339(),
        "level": level,
        "app": "sentry-dashboard",
        "request_id": req_id,
        "method": method,
        "path": path,
        "status": status,
        "latency_ms": (latency_ms * 100.0).round() / 100.0,
        "ip": ip,
        "msg": "http request"
    });
    println!("{record}");

    res
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;

    #[test]
    fn extracts_real_ip_from_proxy_headers() {
        let req = Request::builder()
            .uri("/api/v1/test")
            .header("x-real-ip", "182.2.10.20")
            .body(Body::empty())
            .unwrap();
        assert_eq!(extract_real_ip(&req), "182.2.10.20");

        let req2 = Request::builder()
            .uri("/api/v1/test")
            .header("x-forwarded-for", "114.122.1.2, 10.0.0.1")
            .body(Body::empty())
            .unwrap();
        assert_eq!(extract_real_ip(&req2), "114.122.1.2");
    }
}
