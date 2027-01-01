use super::*;
use crate::discovery;

fn profile(provider: &Provider) -> Profile {
    match provider.identity {
        Identity::Profile(profile) => profile,
        Identity::IdToken { .. } => panic!("{} has an ID token", provider.name),
    }
}

#[test]
fn every_address_is_https_and_every_name_is_used_once() {
    for (i, provider) in ALL.iter().enumerate() {
        let last = match provider.identity {
            Identity::IdToken { jwks_uri, .. } => jwks_uri,
            Identity::Profile(profile) => profile.url,
        };
        for address in [provider.authorization_endpoint, provider.token_endpoint, last] {
            assert!(address.starts_with("https://") && address.is_ascii(), "{address}");
        }
        assert!(!provider.scopes.is_empty() && provider.scopes.iter().all(|s| !s.contains(' ')), "{}", provider.name);
        assert!(ALL[..i].iter().all(|other| other.name != provider.name), "{}", provider.name);
    }
}

#[test]
fn openid_is_asked_for_where_it_is_what_brings_the_id_token() {
    for provider in &ALL {
        let asks = provider.scopes.contains(&"openid");
        // Apple's scopes are only name and email; its token always comes.
        let expects = matches!(provider.identity, Identity::IdToken { .. }) && provider.name != "Apple";
        assert_eq!(asks, expects, "{}", provider.name);
    }
    assert_eq!(APPLE.authorization_extra, [("response_mode", "form_post")]);
}

/// The members read here, from the documents that the providers served on 22
/// December 2026.
#[test]
fn the_settings_agree_with_the_live_discovery_documents() {
    let google = r#"{"issuer":"https://accounts.google.com","authorization_endpoint":"https://accounts.google.com/o/oauth2/v2/auth","token_endpoint":"https://oauth2.googleapis.com/token","jwks_uri":"https://www.googleapis.com/oauth2/v3/certs","response_types_supported":["code"],"id_token_signing_alg_values_supported":["RS256"],"code_challenge_methods_supported":["S256"]}"#;
    let apple = r#"{"issuer":"https://appleid.apple.com","authorization_endpoint":"https://appleid.apple.com/auth/authorize","token_endpoint":"https://appleid.apple.com/auth/token","jwks_uri":"https://appleid.apple.com/auth/keys","response_types_supported":["code"],"id_token_signing_alg_values_supported":["RS256"]}"#;
    let gitlab = r#"{"issuer":"https://gitlab.com","authorization_endpoint":"https://gitlab.com/oauth/authorize","token_endpoint":"https://gitlab.com/oauth/token","jwks_uri":"https://gitlab.com/oauth/discovery/keys","response_types_supported":["code"],"id_token_signing_alg_values_supported":["RS256"],"code_challenge_methods_supported":["S256"]}"#;
    for (provider, issuer, text) in [
        (GOOGLE, "https://accounts.google.com", google),
        (APPLE, "https://appleid.apple.com", apple),
        (GITLAB, "https://gitlab.com", gitlab),
    ] {
        let document = discovery::read(text, issuer).unwrap();
        assert_eq!(document.authorization_endpoint, provider.authorization_endpoint);
        assert_eq!(document.token_endpoint, provider.token_endpoint);
        assert_eq!(document.pkce_s256, provider.pkce == Pkce::Supported);
        let Identity::IdToken { issuer: known, jwks_uri } = provider.identity else { panic!() };
        assert_eq!(document.jwks_uri, jwks_uri);
        assert!(known == Issuer::One(issuer) || matches!(known, Issuer::OneOf(names) if names[0] == issuer));
    }
}

/// The ids and their places, from the example answers in the providers' docs.
#[test]
fn the_id_is_read_from_each_profile() {
    for (provider, body, id) in [
        (GITHUB, r#"{"login":"octocat","id":1,"node_id":"MDQ6VXNlcjE="}"#, "1"),
        (FACEBOOK, r#"{"name":"Jane Smith","id":"1353272134728652"}"#, "1353272134728652"),
        (AMAZON, r#"{"user_id":"amzn1.account.K2LI23KL2LK2","email":"a@example.com","name":"A"}"#, "amzn1.account.K2LI23KL2LK2"),
        (X, r#"{"data":{"id":"2244994945","name":"X Developers","username":"XDevelopers"}}"#, "2244994945"),
        (DISCORD, r#"{"id":"80351110224678912","username":"Nelly","verified":true}"#, "80351110224678912"),
    ] {
        assert_eq!(profile(&provider).subject(body).as_deref(), Some(id), "{}", provider.name);
    }
    let linkedin = r#"{"sub":"782bbtaQ","name":"John Doe","email":"doe@example.com","email_verified":true}"#;
    assert_eq!(LINKEDIN_PERSON.subject(linkedin).as_deref(), Some("782bbtaQ"));
}

#[test]
fn an_answer_without_a_clear_id_names_nobody() {
    let github = profile(&GITHUB);
    for id in ["0", "-1", "1.5", "9007199254740992", "1e300", "null", "true", r#""""#, r#""a b""#, r#""é""#, r#"{"id":1}"#, "[1]"] {
        assert_eq!(github.subject(&format!(r#"{{"id":{id}}}"#)), None, "{id}");
    }
    assert_eq!(github.subject(r#"{"id":9007199254740991}"#).as_deref(), Some("9007199254740991"));
    for body in ["", "[]", "{}", "1", r#"{"message":"Bad credentials"}"#, r#"{"id":1,"id":2}"#] {
        assert_eq!(github.subject(body), None, "{body}");
    }
    let long = |n: usize| github.subject(&format!(r#"{{"id":"{}"}}"#, "7".repeat(n)));
    assert!(long(MAX_SUBJECT).is_some());
    assert_eq!(long(MAX_SUBJECT + 1), None);
    // X puts it one level down.
    assert_eq!(profile(&X).subject(r#"{"id":"1"}"#), None);
}

#[test]
fn a_profile_that_is_too_long_is_not_read() {
    let body = |n: usize| format!(r#"{{"id":1,"x":"{}"}}"#, "x".repeat(n - 15));
    assert_eq!(body(MAX_PROFILE).len(), MAX_PROFILE);
    assert!(profile(&GITHUB).subject(&body(MAX_PROFILE)).is_some());
    assert_eq!(profile(&GITHUB).subject(&body(MAX_PROFILE + 1)), None);
}

#[test]
fn a_steam_id_is_read_only_from_steams_own_address() {
    let id = 76_561_197_960_287_930;
    assert_eq!(steam_id("https://steamcommunity.com/openid/id/76561197960287930"), Some(id));
    assert_eq!(steam_id("http://steamcommunity.com/openid/id/76561197960287930"), Some(id));
    for bad in [
        "",
        "76561197960287930",
        "https://steamcommunity.com/openid/id/",
        "https://steamcommunity.com/openid/id/0",
        "https://steamcommunity.com/openid/id/076561197960287930",
        "https://steamcommunity.com/openid/id/+76561197960287930",
        "https://steamcommunity.com/openid/id/76561197960287930/",
        "https://steamcommunity.com/openid/id/76561197960287930?x",
        "https://steamcommunity.com/openid/id/99999999999999999999",
        "https://steamcommunity.com/id/76561197960287930",
        "https://steamcommunity.com.example.com/openid/id/76561197960287930",
        " https://steamcommunity.com/openid/id/76561197960287930",
    ] {
        assert_eq!(steam_id(bad), None, "{bad}");
    }
}
