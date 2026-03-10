use crate::utils::random_string_lowercase;

/// Proxy connection info, parsed from `host:port:user:pass` format.
/// Maps to the C# `ProxyInfoModel`.
#[derive(Debug, Clone)]
pub struct ProxyInfo {
    pub host: String,
    pub port: String,
    pub username: Option<String>,
    pub password: Option<String>,
}

impl ProxyInfo {
    /// Parse a proxy string in format `host:port` or `host:port:user:pass`.
    pub fn parse(proxy_str: &str) -> Option<Self> {
        let parts: Vec<&str> = proxy_str.split(':').collect();
        if parts.len() < 2 {
            return None;
        }

        let (username, password) = if parts.len() >= 4 {
            (Some(parts[2].to_string()), Some(parts[3].to_string()))
        } else {
            (None, None)
        };

        Some(Self {
            host: parts[0].to_string(),
            port: parts[1].to_string(),
            username,
            password,
        })
    }

    /// Format as `host:port:user:pass` string.
    pub fn full_format(&self) -> String {
        let mut parts = vec![self.host.clone(), self.port.clone()];
        if let Some(ref user) = self.username {
            parts.push(user.clone());
        }
        if let Some(ref pass) = self.password {
            parts.push(pass.clone());
        }
        parts.join(":")
    }

    /// Build a reqwest-compatible proxy URL.
    pub fn to_proxy_url(&self) -> String {
        match (&self.username, &self.password) {
            (Some(user), Some(pass)) => {
                format!("http://{}:{}@{}:{}", user, pass, self.host, self.port)
            }
            _ => format!("http://{}:{}", self.host, self.port),
        }
    }

    /// Render session ID for residential proxy services (lunaproxy, abcproxy, lightningproxies).
    /// Creates a sticky session by appending session parameters to the username.
    /// Maps to C# `ProxyInfoModel.RenderSessionIfIsProxyServer`.
    pub fn render_session_if_proxy_server(source_proxy: &str) -> String {
        let proxy = match Self::parse(source_proxy) {
            Some(p) => p,
            None => return source_proxy.to_string(),
        };

        // Only residential proxies with auth need session rendering
        let username = match &proxy.username {
            Some(u) if !u.is_empty() => u.clone(),
            _ => return source_proxy.to_string(),
        };

        let sess_id = random_string_lowercase(10);
        let sess_time = 1;

        let new_username = if source_proxy.contains("lunaproxy.net") {
            format!("{}-sessid-{}-sesstime-{}", username, sess_id, sess_time)
        } else if source_proxy.contains("abcproxy.") {
            format!("{}-session-{}-sessTime-{}", username, sess_id, sess_time)
        } else if source_proxy.contains("lightningproxies.") {
            format!("{}-session-{}-sessTime-{}", username, sess_id, sess_time)
        } else {
            return source_proxy.to_string();
        };

        let updated = ProxyInfo {
            host: proxy.host,
            port: proxy.port,
            username: Some(new_username),
            password: proxy.password,
        };

        updated.full_format()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_host_port() {
        let p = ProxyInfo::parse("1.2.3.4:8080").unwrap();
        assert_eq!(p.host, "1.2.3.4");
        assert_eq!(p.port, "8080");
        assert!(p.username.is_none());
    }

    #[test]
    fn test_parse_full() {
        let p = ProxyInfo::parse("1.2.3.4:8080:user:pass").unwrap();
        assert_eq!(p.host, "1.2.3.4");
        assert_eq!(p.port, "8080");
        assert_eq!(p.username.unwrap(), "user");
        assert_eq!(p.password.unwrap(), "pass");
    }

    #[test]
    fn test_proxy_url() {
        let p = ProxyInfo::parse("1.2.3.4:8080:user:pass").unwrap();
        assert_eq!(p.to_proxy_url(), "http://user:pass@1.2.3.4:8080");
    }
}
