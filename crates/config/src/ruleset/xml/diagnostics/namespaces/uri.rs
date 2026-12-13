//! Reviewed URI syntax for diagnostic recovery, without lookup or normalization.

/// Validate one ASCII component without decoding or normalizing percent escapes.
/// Additional delimiters depend on the component; authority separators stay out.
fn component(value: &str, delimiters: &[u8]) -> bool {
    let mut bytes = value.bytes();
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            if !bytes.next().is_some_and(|b| b.is_ascii_hexdigit())
                || !bytes.next().is_some_and(|b| b.is_ascii_hexdigit())
            {
                return false;
            }
        } else if !byte.is_ascii_alphanumeric()
            && !b"-._~!$&'()*+,;=".contains(&byte)
            && !delimiters.contains(&byte)
        {
            return false;
        }
    }
    true
}

/// Validate a nonempty authority with optional user information and numeric port.
/// IPv6 uses the standard library. Empty hosts, IPvFuture and scoped IP literals
/// remain unverified; this guard is deliberately narrower than XML acceptance.
fn authority(value: &str) -> bool {
    let host_port = if let Some((user, rest)) = value.split_once('@') {
        if !component(user, b":") {
            return false;
        }
        rest
    } else {
        value
    };
    let port = if let Some(literal) = host_port.strip_prefix('[') {
        let Some((host, suffix)) = literal.split_once(']') else {
            return false;
        };
        if host.parse::<std::net::Ipv6Addr>().is_err() {
            return false;
        }
        if suffix.is_empty() {
            return true;
        }
        let Some(port) = suffix.strip_prefix(':') else {
            return false;
        };
        Some(port)
    } else {
        let (host, port) = match host_port.split_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (host_port, None),
        };
        if host.is_empty() || !component(host, b"") {
            return false;
        }
        port
    };
    port.is_none_or(|value| {
        !value.is_empty()
            && value.bytes().all(|b| b.is_ascii_digit())
            && value.parse::<u16>().is_ok()
    })
}

/// Validate path/query/fragment character classes while retaining lexical identity.
/// Fragments cannot contain another literal number sign; encoded bytes stay raw.
fn suffix(value: &str) -> bool {
    let (before_fragment, fragment) = match value.split_once('#') {
        Some((before, fragment)) => (before, Some(fragment)),
        None => (value, None),
    };
    if fragment.is_some_and(|part| !component(part, b":@/?")) {
        return false;
    }
    let (path, query) = match before_fragment.split_once('?') {
        Some((path, query)) => (path, Some(query)),
        None => (before_fragment, None),
    };
    component(path, b":@/") && query.is_none_or(|part| component(part, b":@/?"))
}

/// Admit the reviewed absolute opaque and hierarchical URI forms without I/O.
/// Hierarchical forms follow RFC 3986 component boundaries with a nonempty host
/// and port in 0..=65535 when present. Broader opaque forms, empty authorities,
/// non-ASCII IRIs and warning-bearing syntax remain outside mapped recovery.
pub(super) fn valid(value: &str) -> bool {
    let Some((scheme, rest)) = value.split_once(':') else {
        return false;
    };
    if !scheme
        .as_bytes()
        .first()
        .is_some_and(u8::is_ascii_alphabetic)
        || !scheme
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"+.-".contains(&b))
        || rest.is_empty()
    {
        return false;
    }
    if let Some(hierarchical) = rest.strip_prefix("//") {
        let end = hierarchical
            .find(['/', '?', '#'])
            .unwrap_or(hierarchical.len());
        authority(&hierarchical[..end]) && suffix(&hierarchical[end..])
    } else {
        rest.bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-._~:".contains(&byte))
    }
}

/// Admit conservative RFC 3986 relative references, retaining escaped bytes.
/// A path's first segment cannot contain a colon. Empty authorities, non-ASCII
/// names, invalid escapes and other unreviewed forms remain unmapped.
pub(super) fn relative(value: &str) -> bool {
    if value.is_empty() {
        return false;
    }
    if let Some(network) = value.strip_prefix("//") {
        let end = network.find(['/', '?', '#']).unwrap_or(network.len());
        return authority(&network[..end]) && suffix(&network[end..]);
    }
    let first_segment = value.split(['/', '?', '#']).next().unwrap_or("");
    !first_segment.contains(':') && suffix(value)
}
