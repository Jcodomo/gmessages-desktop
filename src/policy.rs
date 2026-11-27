//! Decides where a URL is allowed to go. Pure logic, no UI.

use url::Url;

pub const START_URL: &str = "https://messages.google.com/web/conversations";

/// Hosts that may load inside the app window (exact match only).
const IN_APP_HOSTS: &[&str] = &["messages.google.com", "accounts.google.com"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavDecision {
    /// Load inside the app.
    InApp,
    /// Hand to the system default browser (only ever on a user click).
    External,
    /// Refuse entirely.
    Block,
}

pub fn decide(raw: &str) -> NavDecision {
    let Ok(url) = Url::parse(raw) else {
        return NavDecision::Block;
    };
    match url.scheme() {
        // WebView2 internal pages (initial blank document, etc.).
        "about" | "data" | "blob" => NavDecision::InApp,
        "https" => {
            let host = url.host_str().unwrap_or("").to_ascii_lowercase();
            if IN_APP_HOSTS.contains(&host.as_str()) {
                NavDecision::InApp
            } else {
                NavDecision::External
            }
        }
        "http" => {
            let host = url.host_str().unwrap_or("").to_ascii_lowercase();
            // Never load an allowed host without TLS; other http links go out.
            if IN_APP_HOSTS.contains(&host.as_str()) {
                NavDecision::Block
            } else {
                NavDecision::External
            }
        }
        _ => NavDecision::Block,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use NavDecision::*;

    #[test]
    fn allowed_hosts_load_in_app() {
        assert_eq!(decide(START_URL), InApp);
        assert_eq!(decide("https://messages.google.com/web/authentication"), InApp);
        assert_eq!(decide("https://accounts.google.com/v3/signin/identifier"), InApp);
        assert_eq!(decide("https://MESSAGES.google.com/"), InApp);
        assert_eq!(decide("about:blank"), InApp);
    }

    #[test]
    fn plain_http_to_allowed_host_is_blocked() {
        assert_eq!(decide("http://messages.google.com/web"), Block);
    }

    #[test]
    fn lookalike_hosts_are_external() {
        assert_eq!(decide("https://messages.google.com.evil.com/"), External);
        assert_eq!(decide("https://evilmessages.google.com/"), External);
        assert_eq!(decide("https://messages.google.com@evil.com/"), External);
    }

    #[test]
    fn other_sites_are_external() {
        assert_eq!(decide("https://example.com/page"), External);
        assert_eq!(decide("http://example.com/"), External);
    }

    #[test]
    fn dangerous_or_garbage_schemes_are_blocked() {
        assert_eq!(decide("javascript:alert(1)"), Block);
        assert_eq!(decide("file:///C:/Windows/win.ini"), Block);
        assert_eq!(decide("ms-settings:privacy"), Block);
        assert_eq!(decide("not a url"), Block);
    }
}
