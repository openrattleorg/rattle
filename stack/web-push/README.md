# web-push

Sends a message to a browser that subscribed, which shows it also when the site is not open: Web Push, with the message encrypted for its receiver (RFC 8291), the server named by a signed header (VAPID, RFC 8292), and the request itself (RFC 8030). Tracking: [#1461](https://github.com/openrattleorg/rattle/issues/1461). The page's side is [`ui_web::push`](../ui-web/README.md#push-messages), and the service worker of [`ui-pwa`](../ui-pwa/README.md) shows the message.

```rust
let key = web_push::Key::from_secret(&kept)?;             // made once with Key::generate, kept with key.secret()
let services = ["https://push.example.net"];              // the push services that may be called
let sender = Sender::new(key, "mailto:admin@example.com", &services, options)?;

// The page asks for key.public(), subscribes with it, and sends what it got:
let subscription = Subscription::read(&body)?;
sender.allows(&subscription)?;                            // now keep subscription.to_json() with the account

let text = Notice { title: "Your order is on its way", url: Some("/orders/7"), ..Notice::default() }.to_json();
match sender.send(&subscription, &Message { text: &text, keep: 3600, ..Message::default() }, now)? {
    Outcome::Sent => {}
    Outcome::Gone => forget(subscription.endpoint()),     // the person took it back
    Outcome::Busy { retry_after } => later(retry_after),
    Outcome::Refused(status) => log(status),
}
```

`options` are those of [`client`](../client/README.md), with the certificates to trust. [The news example](examples/news.rt) is a whole site: the page, the server and the worker.

## What it keeps

- **The push service cannot read a message.** It is encrypted for the one browser, with a new key pair and a new salt from the OS each time.
- **Only the push services you list are called.** A subscription comes from a browser, so its address may be anything, such as a server inside your own network. The list names whole hosts, over https; a redirect is not followed. `http://` is only for this machine, for tests.
- **A signed header is good for one push service and 12 hours.** A service that keeps it cannot use it at another one.
- **No secret is shown.** The server's private key and a browser's address and secret are in no `Debug`.
- **Nothing a browser sends can end the server.** The key is checked to be a point of P-256, and no code here can panic.

## What it is not

- **Not a list of subscriptions.** Keep them with the account that is signed in, limit how many one account may have, and delete what is `Gone`.
- **Not a queue.** `send` waits for the answer and tries once. Send from a background task, not while a person waits.
- **Not secret about everything.** The push service sees when a message is sent, how long it is, its topic and its urgency. Do not write a password or a code into one: it is shown on a locked screen.
- **Not for every push service yet.** `client` speaks TLS 1.3 only, with ChaCha20-Poly1305 or AES-128-GCM, so a service that has neither cannot be reached.
- **Not for apps outside a browser.** A phone's own push system for native apps is another thing.
- **Tested, not proved, and with no outside review.** No real push service has been called.

## Run the tests

```sh
stack/test.sh web-push
stack/controls.py web-push
```

The unit tests hold the examples of both RFCs: the encrypted message byte for byte, and the signed token, whose signature is checked. The whole way was tried in Chrome on 23 December 2026, with a push service made for the test and a `PushManager` that was a stand-in with real keys: the page decrypted the message with Chrome's own cryptography and checked the signature, and the real service worker got the text. That test is not in the repository, so a browser has to be tried by hand after a change.
