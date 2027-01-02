# games

The scores and achievements of a player: one interface that a game is written against, and behind it Google Play Games over its web API and, for a Mac app, Game Center. Tracking: [#1435](https://github.com/openrattleorg/rattle/issues/1435), [#1436](https://github.com/openrattleorg/rattle/issues/1436).

```rust
// Where the access token comes from: asked at the start, and again when Google says that it has ended.
let access = Bearer::new(move || Ok(Some(sign_in.access_token()?)));
let games = PlayGames::new(access, options);        // an app takes &dyn Games

games.post_score("CgkI-board", 1200)?;              // true when it is the player's best ever
if games.unlock("CgkI-first-win")?.unlocked_now { /* tell the player */ }
games.reach("CgkI-ten-wins", 4)?;                   // at least 4 steps
let around = games.scores("CgkI-board", Span::Week, Among::Everyone, Places::Around, 11)?;
```

The sign-in is the game's: ask it for the scope `google::SCOPE`, and give its access tokens through [`client::bearer`](../client/README.md). The token goes in one header field, over `https://` only; an ended one is renewed once.

## When the service can't be reached

```rust
let me = games.player()?.id;                        // once, when signed in; keep it on the device
let outbox = Outbox::open(&folder, &me)?;
outbox.add(Deed::Score { board: "CgkI-board".into(), score: 1200 })?;   // on the disk when this returns
let sent = outbox.send(&games)?;                    // now, and again when the device is back online
```

- **What fails offline is sent later, and counts once.** A deed leaves the disk after a clear yes, or after a clear no, which `send` gives back in `refused`. An answer that is neither, a sign-in that has ended and a sign-in without the scope leave it waiting.
- **Sending twice does no harm.** When an answer was lost, the deed is sent again. That can't count twice: a board keeps the better score, an achievement is unlocked once, and steps are set to "at least". For that reason there is no call that adds steps.
- **It goes to the player it is of.** `send` asks the service whose sign-in it is before anything else, and sends nothing for another player.
- **It stays small.** Of one board it keeps the highest and the lowest score, since only the service knows which way round is better, so add only scores that the board takes; of one achievement the most steps. At most 1,000 deeds wait.
- **A damaged file is told.** `open` says `Damaged` and leaves the file; `Outbox::forget` removes it.

## Game Center

```rust
// The achievements that take several steps, each with how many: Game Center only knows percent.
let games = GameCenter::new(&[("org.example.ten-wins", 10)]);       // the same &dyn Games
let proof = games.proof()?;                                         // for your server, see below
```

The player is whoever is signed in to Game Center on the Mac. `examples/gamecenter.rt` is a small program that shows and posts.

- **It needs a signed app.** Apple opens Game Center only to an app with an App ID from an Apple developer account and a record in App Store Connect with its boards and achievements, signed with a provisioning profile and the entitlement `com.apple.developer.game-center`. An unsigned program, or one whose signature names no developer, can't use any of it: every call is `NotAllowed`, the text says that the entitlement is missing, and GameKit is not opened.
- **Not signed in is an answer.** Every call is `NotSignedIn`. This crate doesn't show Apple's window for signing in; the person signs in in System Settings.
- **Not on the main thread.** GameKit gives its answers there, so a call there would wait for itself, and is `Unavailable` at once. A game with a window has its own loop; a program without one does its work in `foreign::gamekit::serving`. The first call may greet the player on the screen: that is the system's.
- **A board has to keep the best score.** App Store Connect lets you choose "Best Score" or "Most Recent Score" for a leaderboard. This crate is for the first: with the second, a lower score takes the place of a better one.
- **What was new is found by looking before and after**, since Game Center doesn't say it. When two devices do the same at once, both can say that it was new. When the board can't be read after a score was posted, `post_score` is `false`: posted, but not known as the best.
- **An achievement of the game's own is known by its id in App Store Connect**; another id is `Refused`, as is a board that is not there.

The example can be built once there is a Rattle compiler for macOS. Until it is in an app that is signed with the entitlement, it says that it is missing.

## Who a player is, for your server

```rust
let checker = Checker::new("org.example.game", &[apples_issuer], options)?;     // once
let player = checker.check(&proof, SystemTime::now())?;                         // the id, or why not
```

The game sends the `Proof` over `https://`; the server believes nothing of it before the signature holds. `check` takes a proof of the last five minutes for your bundle id, fetches the certificate from the address in it (a plain path at `apple.com` only), and wants it to be of `Apple Inc.`, in its time, and signed by an authority that you gave. It keeps a certificate as long as Apple's answer allows, for a day at most.

- **You give the authority.** Apple's address gives the certificate alone, without the ones above it, so `issuers` needs the direct issuer (DER), from Apple's page of certificate authorities. `options.tls` needs the roots for the `https://` connection.
- **It can be sent twice.** Whoever has a proof can use it until it is five minutes old. Make your own session from it once, and keep it out of logs.
- **The signed parts have no marks between them.** That is Apple's format. A proof for an app whose bundle id ends in yours passes here too, for a player id with the letters before yours at its end. Compare the whole id, never the start of it.
- **Two things are assumed.** Apple's pages name neither the hash nor the unit of the time. This takes SHA-256 and milliseconds, and has never seen a proof that Apple made. The tests use certificates and signatures that OpenSSL made.

## What it is not

- **Not a proof that a score was won.** A service believes the game on the player's device, and so does this crate.
- **Not the time of the score.** Google counts a score for the day and the week in which it arrives, as far as its pages say; one from the outbox arrives later.
- **Not the saves of a game.** Those are in [`cloud-save`](../cloud-save/README.md).
- **One process for one outbox.** The locks are in memory. Within the process a second `Outbox::open` of the same player and folder is an error while the first is open.
- **Steps cost two requests at Google.** It says of steps only that they are enough, also the next time, so `reach` asks for the list of achievements first to know what is new.
- **Game Center from a Mac only.** An iPhone app isn't covered.
- **Not for Apple Arcade.** A player is known here by the id for the games of your team (`teamPlayerID`). A game in Apple Arcade is to use the id for that one game, which this doesn't give, so neither `apple::GameCenter` nor the check of a player's proof is for such a game.
- **No other service yet.** Microsoft and Steam are tracked in [#1437](https://github.com/openrattleorg/rattle/issues/1437) and [#1438](https://github.com/openrattleorg/rattle/issues/1438).
- **Tested, not proved, and with no outside review.** It has never run against the real Google or the real Game Center: `stack/test.sh games` uses stand-ins on this machine that were written from Google's and Apple's pages. `stack/controls.py games` plants a bug in each guard and requires that its test fails.
