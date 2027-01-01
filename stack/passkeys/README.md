# passkeys

Sign people in with a passkey, from the button to a checked answer: the server's four routes and what they keep. Tracking: [#1415](https://github.com/openrattleorg/rattle/issues/1415). The checks of an answer are [`auth`](../auth/README.md)'s, and the page's side is `ui_web::passkey` in [`ui-web`](../ui-web/README.md).

```rust
// Once, at start. `db` is an Arc<Mutex<Database>> that your own tables may share.
let site = Site { rp_id: "example.com".into(), name: "My app".into(), origins: vec!["https://example.com".into()] };
let passkeys = Passkeys::new(site, Table::open(db)?)?;

// POST /passkey/start and /passkey/finish, for the account that is signed in
passkeys.register_start(request, &Account { handle: &handle, name: "ana@example.com", display_name: "Ana" }, now)?;
passkeys.register_finish(request, body, &handle, now)?;

// POST /sign-in/start and /sign-in/finish, for anybody
passkeys.sign_in_start(request, now)?;
let person = passkeys.sign_in_finish(request, body, now)?;  // person.handle: now start the app's own session
```

The two starts give the `Response` to send. `now` is the time in seconds since 1970. `handle` names the account to the device: make it once with `new_handle` and store it with the account. When a step fails, log the `Error` and send `error.answer()`.

[The accounts example](examples/accounts.rt) is a whole app, page and server, with accounts that have no password.

## What it keeps

- **A challenge works once.** It is 32 bytes from the OS random source, stays on the server, and is forgotten at the first answer that names it, right or wrong. It waits five minutes at most.
- **Only the browser that asked can answer,** only for what it asked, and a new passkey only for the account that asked. The cookie, `__Host-passkeys`, holds a random name for the browser and nothing else.
- **The request is not believed.** The domain and the origins are settings, checked at start. No `Host` or `Origin` field changes them.
- **It does not tell who has an account.** A sign-in asks for no name. An unknown passkey, an account that is gone, a wrong signature and an answer sent twice all get the same 403, and an unknown passkey costs a signature check too.
- **Stored for each passkey:** its account, public key, sign count and backup state, the last two brought up to date at each sign-in. The count never goes down, so a copied passkey stays noticed: `counter_stuck`, a hint and not a proof.
- **One passkey, one account.** One that is stored already is refused, for anybody.
- **It cannot be filled up.** 10,000 challenges wait at most; past that the oldest is dropped.

## What it is not

- **Not the app's session.** After a sign-in, start your own with [`session`](../session/README.md), under a new id. Ask for a fresh sign-in before you let somebody add or remove a passkey.
- **Not the accounts.** When you delete one, remove its passkeys with `store().remove`, or a sign-in still gives its handle.
- **Not a way back in.** Somebody who loses every device needs another way: a second passkey, or the recovery codes of `auth`.
- **Not for security keys that cannot keep a passkey,** nor for a passkey as a second step after a password: the device has to keep the passkey and verify the person.
- **One server's memory.** The challenges are kept in memory: with several servers, send a browser back to the one it started at. A restart ends what was under way; the person tries again.
- **One process for each database file,** as [`db`](../db/README.md) says. For another database, implement `Store`.
- **No limit on attempts.** Put one in front of the routes with [`middleware`](../middleware/README.md). Somebody who sends 10,000 requests within five minutes pushes out the challenges of others.
- **The domain is for ever.** Passkeys made for `example.com` do not work on another domain.
- **Not the same time for every refusal.** Reading the store and checking the signature take what they take; nothing measures the difference.

## How it is tested

`stack/test.sh passkeys` runs whole ceremonies with a device of the test's own, and `stack/controls.py passkeys` plants a bug in each guard and requires that its test fails. When it was written, a test that is not in this repository used the example in Chrome with its virtual authenticator: it added a passkey, signed in with it, and sent each answer a second time. No real phone, computer or security key and no other browser has been tried, nothing here is proved, and nobody outside has reviewed it.
