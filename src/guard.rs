//! Which HTTP requests the service answers at all.

use tiny_http::Method;

/// Why a request must not be served, if it must not. Any page open in a browser
/// can reach a loopback port, so only the console's own pages get through:
/// - browsers name the calling page in `Origin`; it has to be this service;
/// - without a token, `Host` has to be a loopback name, or a hostile domain
///   re-pointed at 127.0.0.1 would count as the same origin;
/// - a write has to be JSON, which a page cannot send to another origin unasked.
///
/// Command-line clients send no `Origin` and pass the first check.
pub fn refusal(
    method: &Method,
    host: Option<&str>,
    origin: Option<&str>,
    content_type: Option<&str>,
    has_token: bool,
) -> Option<(u16, &'static str)> {
    let host = host.unwrap_or_default();
    if let Some(origin) = origin {
        let caller = origin.split_once("://").map(|(_, rest)| rest);
        if !caller.is_some_and(|caller| caller.eq_ignore_ascii_case(host)) {
            return Some((403, "requests from other sites are refused"));
        }
    }
    if !has_token && !is_loopback_host(host) {
        return Some((403, "open Rig at 127.0.0.1 or localhost"));
    }
    let is_json = content_type.is_some_and(|value| {
        let kind = value.split(';').next().unwrap_or_default().trim();
        kind.eq_ignore_ascii_case("application/json")
    });
    if *method == Method::Post && !is_json {
        return Some((415, "send Content-Type: application/json"));
    }
    None
}

/// Whether a `Host` header names this machine, on any port.
fn is_loopback_host(host: &str) -> bool {
    let name = match host.rsplit_once(':') {
        Some((name, port)) if port.bytes().all(|byte| byte.is_ascii_digit()) => name,
        _ => host,
    };
    name == "127.0.0.1" || name == "[::1]" || name.eq_ignore_ascii_case("localhost")
}

#[cfg(test)]
mod tests {
    use super::*;

    const JSON: Option<&str> = Some("application/json");

    fn post(host: &str, origin: Option<&str>, content_type: Option<&str>, token: bool) -> Option<u16> {
        refusal(&Method::Post, Some(host), origin, content_type, token).map(|(status, _)| status)
    }

    #[test]
    fn other_sites_cannot_call_the_api() {
        let host = "127.0.0.1:7311";
        assert_eq!(post(host, Some("https://evil.example"), JSON, false), Some(403));
        assert_eq!(post(host, Some("http://127.0.0.1:3000"), JSON, false), Some(403));
        assert_eq!(post(host, Some("null"), JSON, false), Some(403));
        // The token does not lift the check: other local ports share its cookie.
        assert_eq!(post(host, Some("http://127.0.0.1:3000"), JSON, true), Some(403));
        assert_eq!(post(host, None, Some("text/plain"), false), Some(415));
        assert_eq!(post(host, None, None, false), Some(415));
    }

    #[test]
    fn a_domain_pointed_at_loopback_is_not_the_console() {
        for host in ["evil.example:7311", "127.0.0.1.evil.example", "localhost.evil.example:7311"] {
            let origin = format!("http://{host}");
            assert_eq!(post(host, Some(&origin), JSON, false), Some(403), "{host}");
            assert!(refusal(&Method::Get, Some(host), None, None, false).is_some(), "{host}");
        }
    }

    #[test]
    fn the_console_and_the_command_line_still_work() {
        for host in ["127.0.0.1:7311", "localhost:7311", "[::1]:7311", "[::1]", "localhost"] {
            let origin = format!("http://{host}");
            assert_eq!(post(host, Some(&origin), JSON, false), None, "{host}");
            assert_eq!(post(host, None, Some("application/json; charset=utf-8"), false), None);
            assert!(refusal(&Method::Get, Some(host), None, None, false).is_none(), "{host}");
        }
        // Behind a tunnel or on another machine, the token stands in for loopback.
        let tunnel = "rig-remote.rakshak.dev";
        assert_eq!(post(tunnel, Some("https://rig-remote.rakshak.dev"), JSON, true), None);
        assert_eq!(post("192.168.1.4:7311", Some("http://192.168.1.4:7311"), JSON, true), None);
    }
}
