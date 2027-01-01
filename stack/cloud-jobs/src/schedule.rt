// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! A job that a cloud's scheduler starts: it sends a request to an address of the app at the times that are set there.
//! Anyone can send such a request, so the app has to check who did.
//!
//! - `check`: Google Cloud Scheduler adds an ID token that Google signed, if the schedule is made with a service account
//!   ("Add OIDC token"). <https://docs.cloud.google.com/scheduler/docs/http-target-auth>
//! - `check_azure`: a workflow of Azure Logic Apps with a recurrence and an HTTP action adds an access token that
//!   Microsoft Entra signed, if the action authenticates with a managed identity.
//!   <https://learn.microsoft.com/azure/logic-apps/authenticate-with-managed-identity>
//! - `check_secret`: Amazon EventBridge signs nothing. It adds a secret that the app and the connection of the API
//!   destination share. <https://docs.aws.amazon.com/eventbridge/latest/userguide/eb-target-connection-auth.html>
//!
//! No I/O and no clock: the request, the keys and the time are arguments.

use auth::bearer;
use auth::id_token::{self, Expected, Failure, Issuer};
use auth::jwk::KeySet;
use crypto::ct;
use http::request::Request;

/// Where Google publishes the keys for `check`. They change from time to time, so read them again when `check` says
/// `Failure::UnknownKey`, but not more often than every few minutes: a forged token can name a key that never was.
pub const KEYS: &str = "https://www.googleapis.com/oauth2/v3/certs";

/// Who may start the job.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Caller<'a> {
    /// The audience that is set for the schedule: the full address of this job. A token for another address, which
    /// whoever runs that address could pass on, is refused.
    pub audience: &'a str,
    /// The unique id of the service account, a number of about 21 digits. Not its email address: that can be given to
    /// another account once this one is deleted.
    pub account: &'a str,
}

/// Why a request was refused. For the log; the caller gets no more than a 401.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Forged {
    /// No token, or not one.
    NoToken,
    /// Not signed by the cloud, or not for this address, or not for now.
    Token(Failure),
    /// A token that the cloud signed for somebody else.
    Account,
    /// No secret, or another one.
    Secret,
    /// The app's own secret is shorter than `MIN_SECRET`, so nothing is let in with it.
    ShortSecret,
}

/// Whether `request` comes from the scheduler, at the time `now` (seconds since 1970). `keys` are those at `KEYS`.
///
/// Gives the name of this run, if the request has one: the schedule and its time. The scheduler sends the same again
/// when it got no good answer, so `Once` can tell whether the run was done.
pub fn check(request: &Request, keys: &KeySet, now: u64, caller: &Caller<'_>) -> Result<Option<String>, Forged> {
    let token = bearer::token(request).map_err(|_| Forged::NoToken)?;
    let expected = Expected {
        issuer: Issuer::OneOf(&["https://accounts.google.com", "accounts.google.com"]),
        client_id: caller.audience,
        nonce: None,
        leeway: 30,
        max_age: None,
        // These tokens name the account a second time, in `azp`.
        authorized_parties: &[caller.account],
    };
    let token = id_token::verify(keys, token, now, &expected).map_err(Forged::Token)?;
    if token.subject() != caller.account {
        return Err(Forged::Account);
    }
    let field = |name| request.header(name);
    Ok(field("X-CloudScheduler-JobName").zip(field("X-CloudScheduler-ScheduleTime")).map(|(name, time)| format!("{name} {time}")))
}

/// The workflow that may start the job.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AzureCaller<'a> {
    /// The tenant of Microsoft Entra, a GUID in lower case.
    pub tenant: &'a str,
    /// The audience that is set for the HTTP action: the id of an app registration that stands for this app. Not
    /// `https://management.azure.com/`, which is set if nothing else is: a token for that is worth more than this job.
    pub audience: &'a str,
    /// The client id of the managed identity, a GUID in lower case.
    pub client: &'a str,
}

/// The field in which the workflow names its run: set it in the HTTP action to `@{workflow().run.name}`.
pub const RUN: &str = "X-Schedule-Run";

/// Where Microsoft Entra publishes the keys for `check_azure`. When to read them again: see `KEYS`.
pub fn azure_keys(tenant: &str) -> String {
    format!("https://login.microsoftonline.com/{tenant}/discovery/v2.0/keys")
}

/// Whether `request` comes from the workflow, at the time `now` (seconds since 1970). `keys` are those at `azure_keys`.
///
/// Gives the name of this run, if the request has one in `RUN`. The workflow sends the same again when it got no good
/// answer, so `Once` can tell whether the run was done.
pub fn check_azure(request: &Request, keys: &KeySet, now: u64, caller: &AzureCaller<'_>) -> Result<Option<String>, Forged> {
    let token = bearer::token(request).map_err(|_| Forged::NoToken)?;
    // Which of the two versions a token has is a setting of the app registration.
    let first = format!("https://sts.windows.net/{}/", caller.tenant);
    let second = format!("https://login.microsoftonline.com/{}/v2.0", caller.tenant);
    let expected = Expected {
        issuer: Issuer::OneOf(&[&first, &second]),
        client_id: caller.audience,
        nonce: None,
        leeway: 30,
        max_age: None,
        authorized_parties: &[caller.client],
    };
    let token = id_token::verify(keys, token, now, &expected).map_err(Forged::Token)?;
    // Version 1 names the identity in `appid`, version 2 in `azp`.
    let named = |claim| token.claim(claim).map(|value| value.as_str() == Some(caller.client));
    if !named("appid").or(named("azp")).unwrap_or(false) {
        return Err(Forged::Account);
    }
    Ok(request.header(RUN).map(str::to_string))
}

/// The shortest secret that `check_secret` takes, in bytes.
pub const MIN_SECRET: usize = 32;

/// Whether `request` has `secret` in the field `name`, as the connection of an EventBridge API destination with the
/// authorization type "API key" sends it.
///
/// Whoever sees one such request can send others for as long as the secret is valid, so the address has to be https.
/// The request does not name its run in a field that is known here: the time that the schedule puts into its payload
/// does.
pub fn check_secret(request: &Request, name: &str, secret: &str) -> Result<(), Forged> {
    if secret.len() < MIN_SECRET {
        return Err(Forged::ShortSecret);
    }
    let sent = request.header(name).unwrap_or("");
    if ct::eq(sent.as_bytes(), secret.as_bytes()) { Ok(()) } else { Err(Forged::Secret) }
}
