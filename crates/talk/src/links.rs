//! Web addresses inside a text's words (0.25.8; Declan, 2 Jan 2027: a link in the middle of a message shows no
//! preview, so there was no easy way to copy it). Found on the phone only. Full links (https://, http://), bare
//! domains (example.com/page, www.example.com) and local and private addresses (192.168.1.20:8123,
//! homeassistant.local, http://nas:5000, [fd00::1]:8123), with the full stops, commas, brackets and quotes around
//! them left off. A message that's only a link gets none: its preview card has the actions.

/// The endings a bare domain may have (a word with a dot in it is a link only with one of these).
const ENDINGS: &[&str] = &[
    "com", "org", "net", "au", "io", "dev", "app", "co", "uk", "nz", "us", "ca", "de", "fr", "eu",
    "me", "tv", "ai", "info", "biz", "edu", "gov", "xyz", "site", "online", "store", "shop",
    "blog", "tech", "cloud", "page", "link", "news", "fm", "ly", "gg", "sh", "to", "in", "jp",
    "family", "software", "example", "local", "lan", "internal", "arpa", "home", "test",
];

/// Local names that are links with a port or a path after them (http://nas:5000 needs its http; these don't).
const LOCAL: &[&str] = &["local", "lan", "internal", "arpa", "home"];

/// A link found: what's copied (as written), and the chip's words for it ("example.com/…").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    /// The link as written.
    pub link: String,
    /// Where it goes, short: the host and "/…" when there's more.
    pub short: String,
}

fn trim(piece: &str) -> &str {
    let mut s = piece.trim_start_matches(['(', '[', '<', '"', '\'', '“', '‘', '«']);
    // a [ ] around an IPv6 address stays
    if piece.starts_with('[') && piece.contains("]:")
        || piece.starts_with("[") && piece.contains(']') && piece.contains("::")
    {
        s = piece.trim_start_matches(['(', '<', '"', '\'', '“', '‘', '«']);
    }
    loop {
        let before = s;
        s = s.trim_end_matches(['.', ',', ';', ':', '!', '?', '"', '\'', '”', '’', '»', '>']);
        // a closing bracket is the link's own only when it opened one
        if s.ends_with(')') && s.matches('(').count() < s.matches(')').count() {
            s = s.get(..s.len() - 1).unwrap_or("");
        }
        if s.ends_with(']') && !s.starts_with('[') {
            s = s.get(..s.len() - 1).unwrap_or("");
        }
        if s == before {
            return s;
        }
    }
}

fn is_ipv4(host: &str) -> bool {
    let parts: Vec<&str> = host.split('.').collect();
    parts.len() == 4
        && parts.iter().all(|p| {
            !p.is_empty()
                && p.len() <= 3
                && p.chars().all(|c| c.is_ascii_digit())
                && p.parse::<u32>().is_ok_and(|n| n <= 255)
        })
}

/// The host of a link with no scheme: before any /, ? or #, with its port.
fn host_of(rest: &str) -> &str {
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    rest.get(..end).unwrap_or(rest)
}

fn strip_port(host: &str) -> &str {
    if host.starts_with('[') {
        return host.find(']').and_then(|e| host.get(..=e)).unwrap_or(host);
    }
    match host.rsplit_once(':') {
        Some((h, p)) if !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()) => h,
        _ => host,
    }
}

/// Whether a piece with no scheme is a link: www., an IPv4 address (with a port or path), [IPv6], a local name with
/// a port or path, or a domain with a known ending.
fn bare_link(p: &str) -> bool {
    let lower = p.to_lowercase();
    if lower.contains('@') {
        return false;
    }
    if lower.starts_with("www.") && lower.len() > 5 {
        return true;
    }
    let host = host_of(&lower);
    let rest = lower.get(host.len()..).unwrap_or("");
    let name = strip_port(host);
    let has_port = name.len() < host.len();
    if name.starts_with('[') && name.ends_with(']') && name.contains(':') {
        return true;
    }
    if is_ipv4(name) {
        // a bare dotted number is a version or a date unless it has a port or a path
        return has_port || !rest.is_empty();
    }
    let labels: Vec<&str> = name.split('.').collect();
    if labels.len() < 2
        || labels
            .iter()
            .any(|l| l.is_empty() || !l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
    {
        return false;
    }
    let ending = labels.last().copied().unwrap_or("");
    if !labels
        .iter()
        .any(|l| l.chars().any(|c| c.is_ascii_alphabetic()))
        || ending.chars().any(|c| c.is_ascii_digit())
    {
        return false;
    }
    if LOCAL.contains(&ending) {
        return true;
    }
    // "e.g", "i.e", "a.m": a one-letter part isn't a domain
    ENDINGS.contains(&ending) && labels.first().is_some_and(|l| l.len() >= 2)
}

/// The short words for a link's chip: its host (no "www.") and "/…" when there's a path.
fn short(link: &str) -> String {
    let lower_start = link.to_lowercase();
    let no_scheme = match lower_start.find("://") {
        Some(i) => link.get(i + 3..).unwrap_or(link),
        None => link,
    };
    let host = host_of(no_scheme);
    let host_shown = host
        .strip_prefix("www.")
        .or_else(|| host.strip_prefix("WWW."))
        .unwrap_or(host);
    let rest = no_scheme.get(host.len()..).unwrap_or("");
    if rest.is_empty() || rest == "/" {
        host_shown.to_string()
    } else {
        format!("{host_shown}/…")
    }
}

/// The links in a text, each once, in order. None when the text is only a link (its preview card has the actions).
pub fn links(text: &str) -> Vec<Link> {
    let mut out: Vec<Link> = Vec::new();
    for piece in text.split_whitespace() {
        let p = trim(piece);
        if p.is_empty() {
            continue;
        }
        let lower = p.to_lowercase();
        let link = if let Some(i) = lower.find("://") {
            let scheme = lower.get(..i).unwrap_or("");
            (matches!(scheme, "http" | "https") && lower.len() > i + 3)
                .then(|| p.get(lower.find(scheme).unwrap_or(0)..).unwrap_or(p))
        } else if bare_link(p) {
            Some(p)
        } else {
            None
        };
        if let Some(l) = link {
            if !out.iter().any(|x| x.link == l) {
                out.push(Link {
                    link: l.to_string(),
                    short: short(l),
                });
            }
        }
    }
    let only = out.len() == 1 && out.first().is_some_and(|l| trim(text.trim()) == l.link);
    if only {
        return Vec::new();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ls(t: &str) -> Vec<(String, String)> {
        links(t).into_iter().map(|l| (l.link, l.short)).collect()
    }
    fn p(a: &str, b: &str) -> (String, String) {
        (a.to_string(), b.to_string())
    }

    #[test]
    fn all() {
        assert_eq!(
            ls("go check out https://example.com/cool/thing. It's really cool"),
            vec![p("https://example.com/cool/thing", "example.com/…")]
        );
        assert_eq!(
            ls("(see http://example.org)"),
            vec![p("http://example.org", "example.org")]
        );
        assert_eq!(
            ls("try www.example.com, or example.com.au/page!"),
            vec![
                p("www.example.com", "example.com"),
                p("example.com.au/page", "example.com.au/…")
            ]
        );
        assert_eq!(
            ls("HA is at 192.168.1.20:8123 now"),
            vec![p("192.168.1.20:8123", "192.168.1.20:8123")]
        );
        assert_eq!(
            ls("open homeassistant.local, it's up"),
            vec![p("homeassistant.local", "homeassistant.local")]
        );
        assert_eq!(
            ls("the nas is http://nas:5000 again"),
            vec![p("http://nas:5000", "nas:5000")]
        );
        assert_eq!(
            ls("ipv6 http://[fd00::1]:8123/lovelace works"),
            vec![p("http://[fd00::1]:8123/lovelace", "[fd00::1]:8123/…")]
        );
        assert_eq!(
            ls("or [fd00::1]:8123 direct"),
            vec![p("[fd00::1]:8123", "[fd00::1]:8123")]
        );
        assert_eq!(
            ls("\"https://example.com/a_(b)\" yes"),
            vec![p("https://example.com/a_(b)", "example.com/…")]
        );
        assert_eq!(
            ls("two: https://a.example.com and https://b.example.com/x"),
            vec![
                p("https://a.example.com", "a.example.com"),
                p("https://b.example.com/x", "b.example.com/…")
            ]
        );
        // only a link: its preview has the actions
        assert!(ls("https://example.com/cool").is_empty());
        assert!(ls("  https://example.com/cool.  ").is_empty());
        // not links
        assert!(ls("e.g. this, i.e. that, at 7 a.m.").is_empty());
        assert!(ls("version 17.0.1 and 1.2.3.4 fixed it").is_empty());
        assert!(ls("email me at sam@example.com").is_empty());
        assert!(ls("ok.so what now").is_empty());
        assert!(ls("costs $19.30 each").is_empty());
        assert!(ls("ftp://example.com/file").is_empty());
        assert!(ls("see you at 7:30. bring the file.txt").is_empty());
    }
}
