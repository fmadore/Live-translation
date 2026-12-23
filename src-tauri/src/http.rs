//! What every HTTP client of the app starts from.

/// HTTPS only, through the system's proxy and with the platform's TLS (reqwest's features in
/// `Cargo.toml`). Each caller adds its time limits, and whether it follows a redirect.
pub(crate) fn builder() -> reqwest::ClientBuilder {
    // Plain HTTP exists only for the tests' loopback servers.
    let client = reqwest::Client::builder().https_only(cfg!(not(test)));
    // A developer's own proxy setting must not intercept them.
    #[cfg(test)]
    let client = client.no_proxy();
    client
}
