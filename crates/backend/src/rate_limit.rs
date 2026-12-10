use axum::http::HeaderMap;
use std::collections::{HashMap, VecDeque};
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const MAX_TRACKED_KEYS: usize = 4096;

#[derive(Clone)]
pub struct AuthRateLimiter {
    inner: Arc<Mutex<HashMap<String, VecDeque<Instant>>>>,
    max_requests: u32,
    window: Duration,
}

impl AuthRateLimiter {
    pub fn new(max_requests: u32, window: Duration) -> Self {
        Self {
            inner: Arc::new(Mutex::new(HashMap::new())),
            max_requests: max_requests.max(1),
            window,
        }
    }

    pub fn check(&self, key: &str) -> Result<(), u64> {
        let now = Instant::now();
        let Ok(mut map) = self.inner.lock() else {
            return Ok(());
        };

        if map.len() >= MAX_TRACKED_KEYS && !map.contains_key(key) {
            let window = self.window;
            map.retain(|_, dq| {
                while let Some(front) = dq.front() {
                    if now.duration_since(*front) >= window {
                        dq.pop_front();
                    } else {
                        break;
                    }
                }
                !dq.is_empty()
            });
            if map.len() >= MAX_TRACKED_KEYS {
                map.clear();
            }
        }

        let entries = map.entry(key.to_string()).or_default();
        while let Some(front) = entries.front() {
            if now.duration_since(*front) >= self.window {
                entries.pop_front();
            } else {
                break;
            }
        }

        if entries.len() >= self.max_requests as usize {
            let retry_after = entries
                .front()
                .map(|oldest| {
                    self.window
                        .saturating_sub(now.duration_since(*oldest))
                        .as_secs()
                        .max(1)
                })
                .unwrap_or_else(|| self.window.as_secs().max(1));
            return Err(retry_after);
        }

        entries.push_back(now);
        Ok(())
    }
}

pub fn extract_client_key(headers: &HeaderMap, peer_ip: Option<IpAddr>) -> String {
    if let Some(xff) = headers.get("x-forwarded-for").and_then(|v| v.to_str().ok()) {
        if let Some(first_ip) = xff.split(',').next().map(str::trim).filter(|s| !s.is_empty()) {
            return first_ip.to_string();
        }
    }
    if let Some(real_ip) = headers
        .get("x-real-ip")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return real_ip.to_string();
    }
    peer_ip
        .map(|ip| ip.to_string())
        .unwrap_or_else(|| "local".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_auth_rate_limiter_menolak_saat_batas_terlampaui() {
        let limiter = AuthRateLimiter::new(3, Duration::from_secs(60));
        assert!(limiter.check("203.0.113.10").is_ok());
        assert!(limiter.check("203.0.113.10").is_ok());
        assert!(limiter.check("203.0.113.10").is_ok());

        let blocked = limiter.check("203.0.113.10");
        assert!(matches!(blocked, Err(secs) if secs >= 1));

        // IP berbeda tetap terisolasi
        assert!(limiter.check("203.0.113.11").is_ok());
    }

    #[test]
    fn test_extract_client_key_prioritaskan_forwarded_dan_peer() {
        let mut h = HeaderMap::new();
        h.insert("x-forwarded-for", "198.51.100.5, 10.0.0.1".parse().unwrap());
        assert_eq!(extract_client_key(&h, None), "198.51.100.5");

        let h2 = HeaderMap::new();
        let ip: IpAddr = "192.0.2.8".parse().unwrap();
        assert_eq!(extract_client_key(&h2, Some(ip)), "192.0.2.8");
        assert_eq!(extract_client_key(&h2, None), "local");
    }
}
