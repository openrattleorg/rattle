// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! OpenID Connect sign-in through the system browser, for an installed public client.

use auth::id_token::IdToken;
use auth::oauth::Token;
use client::Roots;
use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
use auth::id_token::{self, Expected};
#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
use auth::oauth::{self, AuthorizationRequest, Nonce, PublicRedirect, State, Verifier};
#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
use client::{Options, url::Url};
#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
use std::net::SocketAddr;
#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) mod browser;
#[cfg(windows)]
mod browser_windows;
#[cfg(windows)]
use self::browser_windows as browser;
#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
mod loopback;

/// Settings from the public client's provider, chosen by the app.
pub struct Registration {
    pub issuer: String,
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    pub jwks_uri: String,
    /// The provider's authorization_response_iss_parameter_supported setting (RFC 9207).
    pub issuer_in_response: bool,
}

/// The public client and the text to show after receiving the browser's answer.
pub struct App {
    pub provider: Registration,
    pub client_id: String,
    /// A space-separated list that includes openid.
    pub scope: String,
    /// The registered loopback path. Give each issuer in the app a distinct path.
    pub redirect_path: String,
    /// Shown as plain text in the page's title and heading.
    pub name: String,
    /// The app's instructions to return to it, shown as plain text.
    pub return_message: String,
}

/// A one-attempt cancellation handle. Clone it to let another thread cancel.
#[derive(Clone, Default)]
pub struct Cancel(Arc<AtomicBool>);

impl Cancel {
    pub fn new() -> Cancel {
        Cancel::default()
    }

    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }

    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    fn check(&self) -> Result<(), Error> {
        if self.0.load(Ordering::Acquire) { Err(Error::Cancelled) } else { Ok(()) }
    }
}

/// A checked identity and provider tokens. The app owns any refresh token.
pub struct SignedIn {
    pub id: IdToken,
    pub tokens: Token,
}

impl std::fmt::Debug for SignedIn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SignedIn { hidden }")
    }
}

/// Errors contain no authorization answer, token or provider-supplied text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Unsupported,
    Settings(&'static str),
    Loopback(io::ErrorKind),
    Browser,
    Cancelled,
    TimedOut,
    /// The authorization response was access_denied.
    Denied,
    /// The authorization response was another provider error.
    Provider,
    Random,
    Clock,
    Request(auth::oauth::Refused),
    TokenEndpoint(client::Error),
    TokenStatus(u16),
    TokenBody(auth::oauth::ReadRefused),
    NoIdToken,
    Keys,
    IdToken(auth::id_token::Failure),
}

/// Runs one attempt. Call on a worker. The browser has five minutes to return.
/// Available on Windows, macOS and Linux. On macOS and Linux it needs process launch.
#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
pub fn sign_in(app: &App, roots: Arc<Roots>, cancel: &Cancel) -> Result<SignedIn, Error> {
    run(app, roots, cancel, Limits::default(), |address: &str| {
        let mut browser = browser::Browser::start(address)?;
        Ok(move || browser.poll())
    }, unix_time)
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
pub fn sign_in(_app: &App, _roots: Arc<Roots>, _cancel: &Cancel) -> Result<SignedIn, Error> {
    Err(Error::Unsupported)
}

/// Runs one attempt with the app's opener. Call on a worker. The opener gets
/// the checked HTTPS URL and should return promptly after opening it in the
/// system browser or showing a link to the person. Return false if it failed.
#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
pub fn sign_in_with(
    app: &App,
    roots: Arc<Roots>,
    cancel: &Cancel,
    open: impl FnOnce(&str) -> bool,
) -> Result<SignedIn, Error> {
    run(app, roots, cancel, Limits::default(), |address: &str| {
        if open(address) { Ok(|| Ok(())) } else { Err(Error::Browser) }
    }, unix_time)
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
pub fn sign_in_with(_app: &App, _roots: Arc<Roots>, _cancel: &Cancel, _open: impl FnOnce(&str) -> bool) -> Result<SignedIn, Error> {
    Err(Error::Unsupported)
}

#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
fn unix_time() -> Result<u64, Error> {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|time: Duration| time.as_secs()).map_err(|_| Error::Clock)
}

#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
pub(crate) struct Limits {
    pub(crate) lifetime: Duration,
    pub(crate) connection_time: Duration,
    pub(crate) ipv4: Option<SocketAddr>,
}

#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
impl Default for Limits {
    fn default() -> Limits {
        Limits { lifetime: Duration::from_secs(300), connection_time: loopback::connection_time(), ipv4: None }
    }
}

#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
pub(crate) fn run<B: FnMut() -> Result<(), Error>>(
    app: &App,
    roots: Arc<Roots>,
    cancel: &Cancel,
    limits: Limits,
    open: impl FnOnce(&str) -> Result<B, Error>,
    now: impl FnOnce() -> Result<u64, Error>,
) -> Result<SignedIn, Error> {
    cancel.check()?;
    validate(app)?;
    let deadline = Instant::now() + limits.lifetime;
    let listener = loopback::open(limits.ipv4)?;
    let host = listener.local_addr().map_err(|error: io::Error| Error::Loopback(error.kind()))?.to_string();
    let redirect_uri = format!("http://{host}{}", app.redirect_path);
    let state = State::new(&crate::random().map_err(|_| Error::Random)?).map_err(Error::Request)?;
    let verifier = Verifier::new(&crate::random().map_err(|_| Error::Random)?).map_err(Error::Request)?;
    let nonce = Nonce::new(&crate::random().map_err(|_| Error::Random)?).map_err(Error::Request)?;
    let request = AuthorizationRequest {
        client_id: &app.client_id, redirect_uri: &redirect_uri, scope: Some(&app.scope),
        state: &state, verifier: Some(&verifier), resource: None, nonce: Some(&nonce), extra: &[],
    };
    let address = oauth::authorization_url(&app.provider.authorization_endpoint, &request).map_err(Error::Request)?;
    cancel.check()?;
    if Instant::now() >= deadline {
        return Err(Error::TimedOut);
    }
    let opening = open(&address);
    cancel.check()?;
    if Instant::now() >= deadline {
        return Err(Error::TimedOut);
    }
    let mut browser = opening?;
    let returned = loopback::wait(listener, &host, app, &state, cancel, deadline, limits.connection_time, &mut browser);
    drop(browser);
    cancel.check()?;
    let code = match returned? {
        PublicRedirect::Code(code) => code,
        PublicRedirect::Denied => return Err(Error::Denied),
        PublicRedirect::Provider => return Err(Error::Provider),
    };

    let options = Options { timeout: crate::TIMEOUT, max_body: auth::discovery::MAX_DOCUMENT, tls: Some(roots), ..Options::default() };
    let tokens = exchange(app, &redirect_uri, code.as_str(), &verifier, &options);
    cancel.check()?;
    let tokens = tokens?;
    let text = tokens.id_token.as_deref().ok_or(Error::NoIdToken)?;
    let keys = crate::key_set(&app.provider.jwks_uri, &options).map_err(|_| Error::Keys);
    cancel.check()?;
    let expected = Expected::new(app.provider.issuer.as_str(), &app.client_id, nonce.as_str());
    let id = id_token::verify(&keys?, text, now()?, &expected).map_err(Error::IdToken);
    cancel.check()?;
    Ok(SignedIn { id: id?, tokens })
}

#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
fn exchange(app: &App, uri: &str, code: &str, verifier: &Verifier, options: &Options) -> Result<Token, Error> {
    let body = oauth::code_request_body(code, &app.client_id, uri, Some(verifier), None).map_err(Error::Request)?;
    let request = crate::form_request(&app.provider.token_endpoint).map_err(Error::TokenEndpoint)?.body(body.as_bytes());
    let answer = client::send(&request, options).map_err(Error::TokenEndpoint)?;
    if answer.status != 200 {
        return Err(Error::TokenStatus(answer.status));
    }
    let text = std::str::from_utf8(&answer.body).map_err(|_| Error::TokenBody(oauth::ReadRefused::Json))?;
    if oauth::parse_error_response(text).is_ok() {
        return Err(Error::TokenStatus(answer.status));
    }
    oauth::parse_token_response(text).map_err(Error::TokenBody)
}

#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
fn validate(app: &App) -> Result<(), Error> {
    for address in [&app.provider.issuer, &app.provider.authorization_endpoint, &app.provider.token_endpoint, &app.provider.jwks_uri] {
        if !address.starts_with("https://") || address.contains(['#', '\\']) || Url::parse(address).is_err() {
            return Err(Error::Settings("the provider needs HTTPS addresses"));
        }
    }
    if app.provider.issuer.contains('?') || app.client_id.is_empty() || !app.scope.split(' ').any(|scope: &str| scope == "openid") {
        return Err(Error::Settings("give an issuer, client ID and a scope containing openid"));
    }
    let path = app.redirect_path.as_str();
    if !path.starts_with('/') || path.contains("//") || path.len() > 1024
        || !path.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte))
        || path.split('/').any(|part: &str| matches!(part, "." | ".."))
    {
        return Err(Error::Settings("give a fixed loopback path"));
    }
    if app.name.len() > 128 || app.return_message.len() > 512 {
        return Err(Error::Settings("the browser page text is too long"));
    }
    Ok(())
}
