# openid

Sign in with any OpenID Connect provider, from the button to a checked ID token (OpenID Connect Core 1.0, the authorization code flow with PKCE), and with GitHub, Discord, X, Amazon, Facebook, LinkedIn and Steam. Issues: [#1408](https://github.com/openrattleorg/rattle/issues/1408), [#1412](https://github.com/openrattleorg/rattle/issues/1412). The checks are [`auth`](../auth/README.md)'s; this crate makes the requests over https with [`client`](../client/README.md), keeps what a sign-in needs until the person comes back, and ties it to their browser.

```rust
let sign_in = openid::SignIn::connect(app, roots, now)?;  // once, at start: reads the provider's document and keys

// GET /sign-in
let answer = sign_in.start(call.request, now)?;           // a 302 to the provider, with a cookie

// GET /sign-in/back, the redirect address registered at the provider
let person = sign_in.finish(call.request, call.body, now)?;
let account = (person.id.issuer(), person.id.subject());  // now start the app's own session

let profile = sign_in.profile(&person)?;                  // name, email, email_verified: each may be None
let token = sign_in.renew(&stored_refresh_token, now)?;   // later, without the person; store token.refresh_token
sign_in.revoke(&stored_refresh_token, now)?;              // at sign-out: the provider forgets the token
```

`app` is an `App`: the issuer's address, which issuer its tokens name (`TokenIssuer::Same` for nearly all), the client id, the secret (`Secret::Text`, or `Secret::None`), the redirect address, the scope and any extra parameters. `roots` are the certificates to trust, `now` is the time in seconds since 1970.

## Google, GitLab and Microsoft

```rust
let app = App::google(client_id, client_secret, back);
let app = App::gitlab("https://gitlab.com", client_id, client_secret, back);  // or a GitLab on your own server
let app = App::entra(Tenant::One(tenant_id), client_id, client_secret, back); // or AnyOrganization, or Anyone
```

They fill in an `App`; everything after that is the same sign-in. Register the app first, with `back`, the full address of the route that calls `finish`:

| Provider | Where to register | What to register |
|---|---|---|
| Google | Google Cloud console, Google Auth Platform, Clients | A client of the type "Web application", with `back` as an authorized redirect URI |
| GitLab | Your user, group or instance settings, Applications | An application with `back` as its redirect URI, "Confidential" on, and the scopes `openid`, `profile` and `email` |
| Microsoft | Microsoft Entra admin center, App registrations | An app with `back` as a redirect URI of the platform "Web", a client secret, and the account types that match the `Tenant` |

- **Google** may name itself with or without `https://` in a token; the person has one account either way.
- **Microsoft with more than one tenant**: each person's issuer is that of their own tenant, checked against the `tid` claim and the key that signed. Anyone with such an account can sign in, so what they may do is for the app to decide, by issuer and subject. **Never decide by the email address: a tenant's administrator can write any address there.**
- To renew without the person, ask for a refresh token: add `offline_access` to `scope` for Microsoft; GitLab gives one by itself. Google wants a parameter in the address instead: `App { extra: &[("access_type", "offline")], ..App::google(...) }`. It gives the token only when the person agrees, so the first time; `("prompt", "consent")` asks again.

## Sign in from a desktop app

Register a **public native client** with your OpenID Connect provider. The provider must accept a loopback redirect with an OS-assigned port and PKCE with S256. Give the app the issuer, authorization endpoint, token endpoint and JWKS URL from the provider's configuration. Copy its `authorization_response_iss_parameter_supported` setting to `issuer_in_response`. All four provider URLs use HTTPS. Give each issuer in the app a distinct registered callback path.

The task below shows the worker and cancellation wiring with the built-in opener. On the current Rattle Linux target, use the `sign_in_with` handoff shown below.

```rust
use openid::desktop::{self, App, Cancel, Registration};

let app = App {
    provider: Registration {
        issuer: "https://login.example".into(),
        authorization_endpoint: "https://login.example/authorize".into(),
        token_endpoint: "https://login.example/token".into(),
        jwks_uri: "https://login.example/keys".into(),
        issuer_in_response: true,
    },
    client_id: "my-desktop-client".into(),
    scope: "openid email".into(),
    redirect_path: "/oauth/back/example".into(),
    name: "My App".into(),
    return_message: "Return to My App to finish signing in.".into(),
};
let cancel = Cancel::new();
let worker_cancel = cancel.clone();
let task = ui_desktop::task::start("sign-in-done", move || {
    desktop::sign_in(&app, roots, &worker_cancel)
})?;
```

Keep the task and the cancellation handle in your window state. Call `cancel.cancel()` when the person cancels, and also when that state is dropped: a window can close without asking its app, and then the sign-in would go on with nobody to take its result.

```rust
struct SignIn { task: ui_desktop::task::Task<Result<desktop::SignedIn, desktop::Error>>, cancel: Cancel }

impl Drop for SignIn {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}
```

Handle `data-on-sign-in-done` on the root element and call `task.take()` once. Other apps can call `sign_in` on their own worker. Use `(person.id.issuer(), person.id.subject())` to identify the account. The app owns the tokens and chooses whether to store a refresh token in its platform credential store.

The built-in `sign_in` launcher uses `ShellExecuteW` on Windows, `/usr/bin/open` on macOS and `/usr/bin/gio` on Linux. A missing executable, handler or failed launch returns `Error::Browser`. Both entry points bind to loopback, with an exclusive port on Windows. In the current Linux Rattle build, `sign_in` returns `Error::Unsupported` because the standard library cannot launch a subprocess yet. Rattle's macOS and Windows targets are still waiting.

`open` and `gio` get the address as a process argument. An app that wants to hand it over in another way uses `sign_in_with`.

An app using `sign_in_with` can ask its UI to display the checked HTTPS link for the person to open in their system browser. The opener returns promptly with `true` when it has handed off the address. Return `false` to report a launch failure.

```rust
let (display, links) = std::sync::mpsc::channel();
let worker = std::thread::spawn(move || {
    desktop::sign_in_with(&app, roots, &worker_cancel, move |address: &str| {
        display.send(address.to_owned()).is_ok()
    })
});
// The app shows the address it takes from links as a system-browser link.
```

The app listens on a free port at `127.0.0.1`, falling back to `[::1]`. The first valid code or provider error closes the listener. Favicon requests and invalid answers leave it open. Eight connections can be read in parallel, with a 16 KiB request head and an 8 KiB query limit. Extra connections wait in the OS queue while slots are full. Every accepted connection has one second, including one that sends nothing. The browser has five minutes overall. The return page renders the app's words as plain text. The app sees `Error::Denied` for `access_denied` and `Error::Provider` for other authorization errors.

Cancellation closes the listener. The built-in subprocess opener is cleaned up once startup returns control. A Windows shell call already running on its worker can finish. A caller's opener runs synchronously, and the attempt checks cancellation and the deadline when it returns. An HTTPS request already in flight keeps the provider client's ten-second timeout. The attempt checks cancellation again when the request returns before doing more work or returning tokens. If a system name lookup outlasts the client deadline, `client` lets that lookup finish separately.

**Desktop discovery.** The app supplies the registration settings. `auth::discovery::read` refuses discovery documents that advertise only the public token authentication method `none`. For those providers, copy the four URLs and issuer response setting from their published metadata.

## Apple

```rust
let key = AppleKey::new(team_id, key_id, &text_of_the_p8_file)?;
let app = App::apple(services_id, key, back);
```

In Apple's developer account, under Certificates, Identifiers & Profiles, register an App ID with Sign in with Apple, a Services ID for the website with its domain and `back`, and a key for Sign in with Apple. `back` has to be `https` with a domain name; Apple takes no `localhost` and no IP address.

- **The client secret makes itself.** Apple wants a token signed with the app's key. Each request gets a new one, good for five minutes, so nothing has to be renewed by hand.
- **The person comes back in a POST** from Apple's page. Give `finish` a `POST` route, and let its path through a guard against requests from other sites: `middleware::csrf::Config::exempt_path`. `finish` itself checks that this browser started the sign-in. Its cookie, `__Host-openid-form`, is `SameSite=None`, or the browser would not send it.
- **The name comes once**, at the person's first sign-in: call `profile` then, and store it. It comes through the browser and nobody signed it, so take it as what the person calls themselves. The email address is only ever the one that Apple signed, and may be a relay address of Apple's.

## GitHub, Discord, X, Amazon, Facebook and LinkedIn

The first five give no ID token, and LinkedIn's does not serve here, as told below. The server asks them who holds the access token that it just got for its own code:

```rust
let sign_in = AccountSignIn::github(client_id, client_secret, back, roots);   // reads nothing yet; the others are
// ::discord, ::x, ::x_with_email, ::amazon, ::facebook and ::linkedin

let answer = sign_in.start(call.request, now)?;            // GET /sign-in
let person = sign_in.finish(call.request, now)?;           // GET /sign-in/back
let account = (person.provider, person.id.as_str());       // now start the app's own session
let profile = sign_in.profile(&person)?;                   // name, email, email_verified: each may be None
```

| Provider | Where to register | What to register |
|---|---|---|
| GitHub | Settings, Developer settings, OAuth Apps | An app with `back` as its authorization callback URL |
| Discord | Developer Portal, your application, OAuth2 | `back` as a redirect |
| X | Developer Console, your app, User authentication settings | An app of the type "Web App" with `back` as a callback URL; for an address at home `127.0.0.1`, not `localhost` |
| Amazon | Login with Amazon, a Security Profile, Web Settings | `back` as an Allowed Return URL |
| Facebook | App Dashboard, Facebook Login, Settings | `back` as a Valid OAuth Redirect URI, with Strict Mode on |
| LinkedIn | Developer Portal, your app | `back` as a redirect URL on the Auth tab, and the product "Sign In with LinkedIn using OpenID Connect" on the Products tab |

- **The account is the id**, never the user name or the address: both can change hands.
- **The name** is the one the person set, or else their user name. **The address** at GitHub is the primary one, asked for in a request of its own; the one on a public profile is not used. The others send it along with the id; X only to `::x_with_email`, for an app that X lets ask for it. Look at `email_verified` before you write to it: X, Amazon and Facebook do not say whether they checked it, so there it is `None`. What they say about a checked account is never taken for it.
- **An access token from elsewhere is never taken.** One that a browser or a phone hands in may have been given to another app, whose owner could then sign in as that person. So there is no call for it.
- **LinkedIn is the weakest of the six: keep the address that the person comes back to out of every log.** Its pages tell of no nonce in the ID token, and offer PKCE only to native apps that LinkedIn enabled it for. So this crate sends neither, does not use the ID token, and asks LinkedIn who holds the access token. The state, the cookie and the single use are as everywhere, so nobody can end a sign-in that another browser began. What is missing is the guard of a stolen code: whoever gets one that was not used yet could put it into a sign-in of their own at your app, and be taken for that person. A code lives for 30 minutes.
- **Facebook takes the app's secret in the address** of the request for the token, from your server over https. This crate puts it in no error; a proxy of yours that opens https must not log it. Each question about a person carries `appsecret_proof`, so you can turn on "Require App Secret". Facebook calls its PKCE a test, so it is sent, but do not count on it.
- **X** ends a code after 30 seconds. A person who waits longer on the way back has to start again.
- **Renewing and giving back**: Discord and X take tokens back. For the others `revoke` answers `Error::NotOffered`: GitHub and Facebook have ways of their own, which are not here, and Amazon's and LinkedIn's pages name none. Discord and Amazon give a refresh token, LinkedIn only to some partners. X gives one only for the scope `offline.access`, which is not asked for. GitHub's OAuth apps get tokens that do not expire. Facebook has no refresh tokens, so `renew` answers `Error::NotOffered` too.

## Steam

Steam speaks OpenID 2.0, an older standard with no client id and no secret. A website has nothing to register:

```rust
let sign_in = SteamSignIn::new(back, roots);               // reads nothing yet

let answer = sign_in.start(call.request, now)?;            // GET /sign-in
let id = sign_in.finish(call.request, now)?;               // GET /sign-in/back: the SteamId; id.get() is the number
```

A game sends the bytes it got from `GetAuthTicketForWebApi`, and the server asks Steam whose they are:

```rust
let steam = SteamApi::publisher(key, roots);               // or ::user, with the key of a Steam account
let player = steam.player(app_id, &ticket, "my-service")?; // id, owner, vac_banned, publisher_banned
let name = steam.name(player.id.get())?;                   // None when Steam tells none
```

- **What the browser brings proves nothing until Steam says so.** Each answer goes back to Steam (`check_authentication`), and only a clear yes gives an id. Before that, the answer has to come from Steam's own address, carry exactly the return address of this sign-in, name an id in Steam's own form, and have all of that under its signature.
- **The return address carries the state**, and Steam signs it. So an answer works once, and only in the browser that started.
- **`identity` names your service.** Give the same text to `GetAuthTicketForWebApi` in the game. Steam then refuses a ticket that was made for somebody else.
- **Take a ticket once, over `https`**, and start your own session for the id. This crate does not remember the tickets it has seen.
- **Bans and lent games are for the app to decide.** `owner` is another id than `id` when the game is lent.
- **The id is the account.** A name can change at any time and two players can have the same one.
- The web API key goes in a header, never in an address. A publisher's key belongs on a server only.

### Achievements, stats and scores

The game's own server sets them, with the publisher's key ([#1438](https://github.com/openrattleorg/rattle/issues/1438)):

```rust
steam.unlock(app_id, player.id, "ACH_WIN")?;                        // one achievement
steam.set_stats(app_id, player.id, &[("wins", 3), ("ACH_WIN", 0)])?; // several values; 0 takes an achievement back
steam.post_score(app_id, board, player.id, 1200, Keep::Best)?;      // or Keep::Latest
let top = steam.scores(app_id, board, Places::Ranks { first: 1, last: 10 })?;             // id, score, rank
let near = steam.scores(app_id, board, Places::Around { player: player.id, before: 2, after: 2 })?;
let has = steam.achievements(app_id, player.id)?;                   // name, unlocked, at
let stats = steam.stats(app_id, player.id)?;                        // name and value
```

`Keep` and `Places` are in `auth::steam::scores`. `board` is the number of the leaderboard at Steam.

- **The player is whoever signed in.** These calls take a `SteamId`, which a checked sign-in gives, and no number. For a later request keep `id.get()` in your own session and make it a `SteamId` again with `SteamId::from_own_records`. Never do that with a number that a request brought: this crate cannot tell.
- **Decide on the server what was earned.** The game can say anything. Set the leaderboard to trusted writes at Steam, and let achievements and stats be set by a server, or a changed game can go past yours.
- **Only Steam's clear yes is a yes.** `NotDone` holds the number that Steam gave. After an error on the way it may have been done or not; ask again, since a value replaces the old one and no call adds to it.
- **100 places in one request** at most.
- **What needs Steam on the player's machine is not here.** Reading and writing saves in Steam Cloud from a game, unlocking without a server, and the notice in the game go through Steam's own native library. It is closed and this repository does not hold it. Steam also has a web way to a player's cloud files, with a token that the player grants. That is not here either.
- Not here: making a leaderboard or listing them, a score's extra details, and the places of friends.

## What it keeps

- **Only https, only to who it should be.** The provider's certificate has to lead to `roots`. An answer that redirects is an error, never followed.
- **Each sign-in is used once.** The state, and what the provider knows of the PKCE verifier (not LinkedIn) and the nonce, come from the OS random source, are kept on the server, and are forgotten the moment that browser comes back with the state, whether or not the sign-in works. Steam has neither verifier nor nonce of ours: its state is part of the address to come back to, which Steam confirms with the rest of its answer.
- **Only the browser that started can finish.** A link that carries somebody else's code and state does nothing. The cookie, `__Host-openid`, holds a random name for the browser and no secret of the sign-in.
- **It cannot be filled up.** A sign-in waits ten minutes at most, and 10,000 wait at most; past that the oldest is dropped.
- **A new key of the provider just works.** When a token names an unknown key, the keys are fetched again once, and not more often than once a minute. Keys older than a day are fetched again before they are used.
- **A profile is the person's own.** An answer about another subject is refused. `email_verified` is the word of whoever named that address.
- **The refresh token to use next is always there.** A renewal gives the new one, or the old one when none came.
- **No secret is shown.** The client secret, the code and the tokens are in no error and in no `Debug`, and neither is a profile.

## What it is not

- **Not the app's session.** After `finish`, start your own with [`session`](../session/README.md), under a new id.
- **Not a store for tokens.** Keep the refresh token yourself, and renew once at a time for each person: a provider that sees an old one again may end them all.
- **One server's memory.** The sign-ins that wait are kept in memory: with several servers, send a browser back to the one it started at. A restart ends the sign-ins that were under way; the person tries again.
- **Not a way to reach an account by e-mail address.** Find it by issuer and subject together. An address can change hands.
- **Tested, not proved, and with no outside review.** `stack/test.sh openid` runs whole sign-ins against a provider on loopback that speaks TLS and checks what it is sent. The documents of Google, GitLab.com, Microsoft and Apple were read from the real addresses on 23 December 2026, and the answers of GitHub, Discord, X, Amazon, Facebook and LinkedIn in the tests are made up after their pages, not recorded, but nobody has signed in with a real account yet. For Steam the tests ask a stand-in on loopback that was written from the documentation, and Steam itself was never asked. Its page on session tickets shows no example answer, so the names of the fields in that answer come from what other clients read. The same goes for every answer about achievements, stats and scores, and for the values 1 and 0 of an achievement. `stack/controls.py openid` plants a bug in each guard and requires that its test fails.
