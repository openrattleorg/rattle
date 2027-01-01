//! Settings of the well-known sign-in providers: where to send the browser,
//! where to change the code for a token, what to ask for, and how to learn who
//! signed in. Every value is from the provider's own page or its live
//! discovery document, named above it and read on 22 December 2026.
//!
//! These are constants, not a client: `client_id`, the secret and the redirect
//! address come from the app's own registration at the provider, and the
//! caller makes the requests. A provider that is not here, GitLab on your own
//! server or one Microsoft tenant is read with `discovery`.
//!
//! Two ways to learn who signed in, and they are not equal:
//!
//! - `Identity::IdToken`: a signed token, checked with `id_token::verify`.
//! - `Identity::Profile`: no ID token. The app asks the provider's profile
//!   address with the access token and reads the id from the answer. Do that
//!   only with an access token that your own server got for its own code. One
//!   that a browser or a mobile app hands in may have been given to another
//!   app, whose owner could then sign in here as that person.

use crate::id_token::{Issuer, MAX_SUBJECT};
use json::Value;

/// The longest profile answer read, in bytes.
pub const MAX_PROFILE: usize = 256 * 1024;

/// How the app names itself at the token endpoint (RFC 6749, section 2.3.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClientAuth {
    /// `client_id` and `client_secret` as parameters.
    Parameters,
    /// The `Authorization: Basic` field.
    Basic,
}

/// How the code is sent to the token endpoint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenRequest {
    /// A POST with a form body, as RFC 6749 asks.
    PostForm,
    /// A GET with the parameters, the secret among them, in the address: keep
    /// that address out of every log.
    GetQuery,
}

/// What the provider says about PKCE (RFC 7636) with `S256`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pkce {
    /// A request without it is refused.
    Required,
    /// Documented or advertised: send it.
    Supported,
    /// Not mentioned in the pages read. Nothing is known about sending it.
    NotDocumented,
}

/// Where the answer to "who is this" comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Identity {
    /// An ID token. `issuer` goes into `id_token::Expected`; `jwks_uri` is
    /// where `jwk::KeySet` is read from.
    IdToken { issuer: Issuer<'static>, jwks_uri: &'static str },
    /// A GET of `url` with `Authorization: Bearer` and the access token.
    Profile(Profile),
}

/// A profile address and the place of the person's id in its answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Profile {
    pub url: &'static str,
    /// The member names that lead to the id.
    pub id: &'static [&'static str],
}

impl Profile {
    /// The provider's id for the person, from the body of a 200 answer. Text
    /// or a whole number above zero; `None` for anything else, so an error
    /// answer never names a person.
    pub fn subject(&self, body: &str) -> Option<String> {
        if body.len() > MAX_PROFILE {
            return None;
        }
        let mut value = &json::decode(body).ok()?;
        for name in self.id {
            value = value.get(name)?;
        }
        match value {
            Value::String(id) if !id.is_empty() && id.len() <= MAX_SUBJECT && id.bytes().all(|b| b.is_ascii_graphic()) => {
                Some(id.clone())
            }
            // Above 2^53 - 1 two ids could read as one.
            Value::Number(n) if *n >= 1.0 && *n <= crate::id_token::MAX_TIME as f64 && n.fract() == 0.0 => {
                Some((*n as u64).to_string())
            }
            _ => None,
        }
    }
}

/// One provider.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Provider {
    /// For a button, and to store beside the subject: two providers may use
    /// the same id for two people.
    pub name: &'static str,
    pub authorization_endpoint: &'static str,
    pub token_endpoint: &'static str,
    /// What a sign-in needs, the email address included where there is one.
    /// Joined with a space.
    pub scopes: &'static [&'static str],
    /// Parameters that the authorization request needs beyond those of RFC
    /// 6749, PKCE and the nonce.
    pub authorization_extra: &'static [(&'static str, &'static str)],
    pub token_request: TokenRequest,
    pub client_auth: ClientAuth,
    pub pkce: Pkce,
    pub identity: Identity,
}

/// Every provider here. Steam is apart (`steam_id`): it has no OAuth sign-in.
pub const ALL: [Provider; 10] = [GOOGLE, APPLE, MICROSOFT, GITHUB, FACEBOOK, AMAZON, X, DISCORD, LINKEDIN, GITLAB];

/// Google. Its page allows the issuer with and without `https://`.
/// <https://developers.google.com/identity/openid-connect/openid-connect>
/// <https://accounts.google.com/.well-known/openid-configuration>
pub const GOOGLE: Provider = Provider {
    name: "Google",
    authorization_endpoint: "https://accounts.google.com/o/oauth2/v2/auth",
    token_endpoint: "https://oauth2.googleapis.com/token",
    scopes: &["openid", "email", "profile"],
    authorization_extra: &[],
    token_request: TokenRequest::PostForm,
    client_auth: ClientAuth::Parameters,
    pkce: Pkce::Supported,
    identity: Identity::IdToken {
        issuer: Issuer::OneOf(&["https://accounts.google.com", "accounts.google.com"]),
        jwks_uri: "https://www.googleapis.com/oauth2/v3/certs",
    },
};

/// Apple.
///
/// - With any scope the answer has to be asked for as `form_post`: the browser
///   then sends the code in a cross-site POST, and a cookie that is
///   `SameSite=Lax` or `Strict` does not come with it.
/// - The `client_secret` is a JWT that the app signs with ES256: `iss` the
///   team id, `sub` the client id, `aud` `https://appleid.apple.com`, valid for
///   at most 15777000 seconds.
/// - The person's name comes once, in the `user` parameter of the first
///   sign-in and not in the ID token: store it then.
/// - The redirect address has to be HTTPS with a domain name: no `localhost`
///   and no IP address.
///
/// <https://developer.apple.com/documentation/signinwithapplerestapi/request-an-authorization-to-the-sign-in-with-apple-server.>
/// <https://developer.apple.com/documentation/signinwithapplerestapi/generate-and-validate-tokens>
/// <https://developer.apple.com/documentation/accountorganizationaldatasharing/creating-a-client-secret>
/// <https://developer.apple.com/documentation/signinwithapple/verifying-a-user>
/// <https://appleid.apple.com/.well-known/openid-configuration>
pub const APPLE: Provider = Provider {
    name: "Apple",
    authorization_endpoint: "https://appleid.apple.com/auth/authorize",
    token_endpoint: "https://appleid.apple.com/auth/token",
    scopes: &["name", "email"],
    authorization_extra: &[("response_mode", "form_post")],
    token_request: TokenRequest::PostForm,
    client_auth: ClientAuth::Parameters,
    pkce: Pkce::NotDocumented,
    identity: Identity::IdToken {
        issuer: Issuer::One("https://appleid.apple.com"),
        jwks_uri: "https://appleid.apple.com/auth/keys",
    },
};

/// Microsoft, for accounts of any organization and personal ones (`common`).
/// The issuer has the person's tenant in it, so it differs from one person to
/// the next: `Issuer::PerTenant`. The `email` claim may be wrong and can
/// change, and must never decide who someone is. For one tenant only, use
/// `discovery` with `https://login.microsoftonline.com/TENANT-ID/v2.0`.
/// <https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc>
/// <https://learn.microsoft.com/en-us/entra/identity-platform/v2-oauth2-auth-code-flow>
/// <https://learn.microsoft.com/en-us/entra/identity-platform/id-token-claims-reference>
/// <https://learn.microsoft.com/en-us/entra/identity-platform/access-tokens>
/// <https://login.microsoftonline.com/common/v2.0/.well-known/openid-configuration>
pub const MICROSOFT: Provider = Provider {
    name: "Microsoft",
    authorization_endpoint: "https://login.microsoftonline.com/common/oauth2/v2.0/authorize",
    token_endpoint: "https://login.microsoftonline.com/common/oauth2/v2.0/token",
    scopes: &["openid", "profile", "email"],
    authorization_extra: &[],
    token_request: TokenRequest::PostForm,
    client_auth: ClientAuth::Parameters,
    pkce: Pkce::Supported,
    identity: Identity::IdToken {
        issuer: Issuer::PerTenant { before: "https://login.microsoftonline.com/", after: "/v2.0" },
        jwks_uri: "https://login.microsoftonline.com/common/discovery/v2.0/keys",
    },
};

/// GitHub. OAuth only, no ID token. The token answer is a form unless the
/// request says `Accept: application/json`, and the API refuses a request
/// without a `User-Agent`. The profile shows only a public address;
/// `https://api.github.com/user/emails` lists all, each with `verified`.
/// <https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps>
/// <https://docs.github.com/en/rest/users/users#get-the-authenticated-user>
/// <https://docs.github.com/en/rest/users/emails>
/// <https://docs.github.com/en/rest/using-the-rest-api/getting-started-with-the-rest-api>
pub const GITHUB: Provider = Provider {
    name: "GitHub",
    authorization_endpoint: "https://github.com/login/oauth/authorize",
    token_endpoint: "https://github.com/login/oauth/access_token",
    scopes: &["user:email"],
    authorization_extra: &[],
    token_request: TokenRequest::PostForm,
    client_auth: ClientAuth::Parameters,
    pkce: Pkce::Supported,
    identity: Identity::Profile(Profile { url: "https://api.github.com/user", id: &["id"] }),
};

/// Facebook. The token endpoint is documented as a GET, and the addresses
/// carry a version of the Graph API, which Facebook retires after a time. The
/// id is made for this app: another app sees another id for the same person.
/// Its page on OpenID Connect with a code calls that flow "still in testing",
/// so the profile is used here.
/// <https://developers.facebook.com/docs/facebook-login/guides/advanced/manual-flow>
/// <https://developers.facebook.com/docs/graph-api/reference/user>
/// <https://developers.facebook.com/docs/graph-api/overview>
pub const FACEBOOK: Provider = Provider {
    name: "Facebook",
    authorization_endpoint: "https://www.facebook.com/v27.0/dialog/oauth",
    token_endpoint: "https://graph.facebook.com/v27.0/oauth/access_token",
    scopes: &["public_profile", "email"],
    authorization_extra: &[],
    token_request: TokenRequest::GetQuery,
    client_auth: ClientAuth::Parameters,
    pkce: Pkce::NotDocumented,
    identity: Identity::Profile(Profile { url: "https://graph.facebook.com/v27.0/me?fields=id,name,email", id: &["id"] }),
};

/// Amazon. The token endpoint of any region works; this is North America's.
/// <https://developer.amazon.com/docs/login-with-amazon/authorization-code-grant.html>
/// <https://developer.amazon.com/docs/login-with-amazon/obtain-customer-profile.html>
pub const AMAZON: Provider = Provider {
    name: "Amazon",
    authorization_endpoint: "https://www.amazon.com/ap/oa",
    token_endpoint: "https://api.amazon.com/auth/o2/token",
    scopes: &["profile"],
    authorization_extra: &[],
    token_request: TokenRequest::PostForm,
    client_auth: ClientAuth::Parameters,
    pkce: Pkce::Supported,
    identity: Identity::Profile(Profile { url: "https://api.amazon.com/user/profile", id: &["user_id"] }),
};

/// X. A code is good for 30 seconds. The email address needs the scope
/// `users.email` as well, and `user.fields=confirmed_email` in the address.
/// <https://docs.x.com/fundamentals/authentication/oauth-2-0/authorization-code>
/// <https://docs.x.com/fundamentals/authentication/oauth-2-0/user-access-token>
/// <https://docs.x.com/x-api/users/get-my-user>
pub const X: Provider = Provider {
    name: "X",
    authorization_endpoint: "https://x.com/i/oauth2/authorize",
    token_endpoint: "https://api.x.com/2/oauth2/token",
    scopes: &["tweet.read", "users.read"],
    authorization_extra: &[],
    token_request: TokenRequest::PostForm,
    client_auth: ClientAuth::Basic,
    pkce: Pkce::Required,
    identity: Identity::Profile(Profile { url: "https://api.x.com/2/users/me", id: &["data", "id"] }),
};

/// Discord. The API refuses a request without a valid `User-Agent`. In the
/// profile, `verified` is about the email address.
/// <https://docs.discord.com/developers/topics/oauth2>
/// <https://docs.discord.com/developers/resources/user>
/// <https://docs.discord.com/developers/reference>
pub const DISCORD: Provider = Provider {
    name: "Discord",
    authorization_endpoint: "https://discord.com/oauth2/authorize",
    token_endpoint: "https://discord.com/api/oauth2/token",
    scopes: &["identify", "email"],
    authorization_extra: &[],
    token_request: TokenRequest::PostForm,
    client_auth: ClientAuth::Parameters,
    pkce: Pkce::Supported,
    identity: Identity::Profile(Profile { url: "https://discord.com/api/v10/users/@me", id: &["id"] }),
};

/// LinkedIn. Its guide names one issuer and its discovery document another, so
/// both are taken. Neither says that the ID token repeats the nonce, and PKCE is
/// only for native apps that LinkedIn enabled it for, so `openid` asks
/// `LINKEDIN_PERSON` who signed in. The token answer in its guide has no
/// `token_type`: `oauth::parse_bearer_response`.
/// <https://learn.microsoft.com/en-us/linkedin/consumer/integrations/self-serve/sign-in-with-linkedin-v2>
/// <https://www.linkedin.com/oauth/.well-known/openid-configuration>
pub const LINKEDIN: Provider = Provider {
    name: "LinkedIn",
    authorization_endpoint: "https://www.linkedin.com/oauth/v2/authorization",
    token_endpoint: "https://www.linkedin.com/oauth/v2/accessToken",
    scopes: &["openid", "profile", "email"],
    authorization_extra: &[],
    token_request: TokenRequest::PostForm,
    client_auth: ClientAuth::Parameters,
    pkce: Pkce::NotDocumented,
    identity: Identity::IdToken {
        issuer: Issuer::OneOf(&["https://www.linkedin.com", "https://www.linkedin.com/oauth"]),
        jwks_uri: "https://www.linkedin.com/oauth/openid/jwks",
    },
};

/// Where LinkedIn tells who holds an access token, with the same id as in its ID
/// token. Read on 24 December 2026.
/// <https://learn.microsoft.com/en-us/linkedin/consumer/integrations/self-serve/sign-in-with-linkedin-v2>
pub const LINKEDIN_PERSON: Profile = Profile { url: "https://api.linkedin.com/v2/userinfo", id: &["sub"] };

/// GitLab.com. For GitLab on your own server use `discovery` with its address.
/// <https://docs.gitlab.com/integration/openid_connect_provider/>
/// <https://docs.gitlab.com/api/oauth2/>
/// <https://gitlab.com/.well-known/openid-configuration>
pub const GITLAB: Provider = Provider {
    name: "GitLab",
    authorization_endpoint: "https://gitlab.com/oauth/authorize",
    token_endpoint: "https://gitlab.com/oauth/token",
    scopes: &["openid", "profile", "email"],
    authorization_extra: &[],
    token_request: TokenRequest::PostForm,
    client_auth: ClientAuth::Parameters,
    pkce: Pkce::Supported,
    identity: Identity::IdToken {
        issuer: Issuer::One("https://gitlab.com"),
        jwks_uri: "https://gitlab.com/oauth/discovery/keys",
    },
};

/// Steam's OpenID 2.0 endpoint. OpenID 2.0 is not OpenID Connect: there is no
/// `client_id`, no code and no token. Steam's page names
/// <https://steamcommunity.com/openid/>, whose document named this address as
/// the endpoint on 23 December 2026.
/// <https://partner.steamgames.com/doc/features/auth>
pub const STEAM_ENDPOINT: &str = "https://steamcommunity.com/openid/login";

/// The 64-bit Steam id in `openid.claimed_id`. Steam's two pages write that
/// address with `http` and with `https`; both are read.
///
/// **This reads the id and proves nothing.** The browser brings the answer, so
/// anyone can write one. Before the id is used, the caller has to check what
/// OpenID 2.0, section 11, asks: `openid.return_to` is this app's address,
/// `openid.op_endpoint` is Steam's, the `openid.response_nonce` was not seen
/// before, `openid.signed` lists these fields and `openid.claimed_id`, and
/// Steam itself answers `is_valid:true` when all the fields are posted back to
/// `STEAM_ENDPOINT` with `openid.mode` changed to `check_authentication`.
/// `steam::read` does the checks and `openid::SteamSignIn` asks Steam.
/// <https://openid.net/specs/openid-authentication-2_0.html#verification>
/// <https://partner.steamgames.com/doc/features/auth>
/// <https://steamcommunity.com/dev>
pub fn steam_id(claimed_id: &str) -> Option<u64> {
    let digits = ["https://steamcommunity.com/openid/id/", "http://steamcommunity.com/openid/id/"]
        .iter()
        .find_map(|start| claimed_id.strip_prefix(start))?;
    steam_number(digits)
}

/// A Steam id written as a number.
pub(crate) fn steam_number(digits: &str) -> Option<u64> {
    // `parse` alone would take "+1" and "01", a second name for one account.
    if digits.starts_with('0') || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

#[cfg(test)]
mod tests;
