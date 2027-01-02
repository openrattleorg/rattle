//! Whether the `Origin` that a browser sent (RFC 6454 section 7) is this site.

/// Whether `origin` names `host`, the request's `Host`: `http://` or `https://`, then the host with its port as
/// `Host` has them, in any case, and nothing after. `over_tls` says that browsers reach this site over TLS: then
/// only an `https://` origin is this site, since a page of the same name that came over plain HTTP may be
/// anyone's. Where that is not known (a proxy may end TLS in front), both schemes are taken.
pub fn is_this_site(origin: &str, host: &str, over_tls: bool) -> bool {
    let authority = origin.strip_prefix("https://").or_else(|| origin.strip_prefix("http://").filter(|_| !over_tls));
    authority.is_some_and(|authority| authority.eq_ignore_ascii_case(host))
}
