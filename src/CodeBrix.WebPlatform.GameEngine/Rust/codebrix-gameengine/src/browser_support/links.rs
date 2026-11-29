//! External links: which addresses the browser module opens (in a new tab; the opened page's
//! `opener` is cut, so it cannot reach back to the game's page), and what a request comes to.

/// The address to open, or `None`: only an absolute `http://` or `https://` address with a host,
/// no user name or password in it (`https://bank.example@evil.example/` opens `evil.example`: an
/// address shaped to mislead, refused) and no white space or control characters (the engine's
/// `open_link` also lets `mailto:` through; the browser module opens web pages only).
pub fn openable_link(url: &str) -> Option<&str> {
    let url = url.trim();
    if url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return None;
    }
    let lower = url.to_ascii_lowercase();
    let rest = lower.strip_prefix("https://").or_else(|| lower.strip_prefix("http://"))?;
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.contains('@') {
        return None;
    }
    (!authority.is_empty() && !authority.starts_with(':')).then_some(url)
}

/// What became of a link the game asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkOutcome {
    /// The browser opened a new tab (the page there has no opener).
    Opened,
    /// Not an absolute http or https address with a host: nothing was asked of the browser.
    NotAWebPage,
    /// The browser refused the new tab (its popup blocker: the request was not made inside a
    /// user action - a click, tap or key press - such as one made from a gamepad button).
    Blocked,
}

impl LinkOutcome {
    /// What `window.open(url, "_blank")` answered: a window (`opened`) or none / an error. It is
    /// opened WITHOUT the `noopener` feature, because `window.open` answers no window at all when
    /// that feature is given (by specification), so "opened" could not be told from "blocked";
    /// the opener is cut on the window it answers instead.
    pub fn of_window_open(opened: bool) -> LinkOutcome {
        if opened {
            LinkOutcome::Opened
        } else {
            LinkOutcome::Blocked
        }
    }

    /// Whether the game must be told the link was refused (every outcome but `Opened`).
    pub fn is_refused(self) -> bool {
        self != LinkOutcome::Opened
    }
}

/// The target the link is opened in.
pub const LINK_TARGET: &str = "_blank";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_web_pages_with_a_host_open() {
        assert_eq!(openable_link(" https://kenney.nl/assets "), Some("https://kenney.nl/assets"));
        assert_eq!(openable_link("HTTP://Example.org"), Some("HTTP://Example.org"));
        for bad in ["mailto:someone@example.org", "javascript:alert(1)", "https://", "https:///path", "http://:80", "ftp://x.org", "https://a b.org", "/relative", "data:text/html,x", "https://x.org/\u{7}"] {
            assert_eq!(openable_link(bad), None, "{bad}");
        }
        assert_eq!(LINK_TARGET, "_blank");
    }

    #[test]
    fn a_link_with_a_user_name_or_password_is_refused() {
        for bad in ["https://bank.example@evil.example/login", "https://user:pass@example.org/", "http://@example.org", "https://a\\@b.example/"] {
            assert_eq!(openable_link(bad), None, "{bad}");
        }
        // An @ after the authority (a path, a query) is an ordinary character.
        assert_eq!(openable_link("https://example.org/people/@someone?x=a@b"), Some("https://example.org/people/@someone?x=a@b"));
    }

    #[test]
    fn a_link_is_refused_unless_the_browser_opened_it() {
        assert_eq!(LinkOutcome::of_window_open(true), LinkOutcome::Opened);
        assert_eq!(LinkOutcome::of_window_open(false), LinkOutcome::Blocked);
        assert!(!LinkOutcome::Opened.is_refused());
        assert!(LinkOutcome::Blocked.is_refused() && LinkOutcome::NotAWebPage.is_refused());
    }
}
