# games

The scores and achievements of a player: one interface that a game is written against, and Google Play Games over its web API as the first service behind it. Tracking: [#1435](https://github.com/openrattleorg/rattle/issues/1435).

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
- **It goes to the player it is of.** `send` asks Google whose sign-in it is before anything else, and sends nothing for another player.
- **It stays small.** Of one board it keeps the highest and the lowest score, since only Google knows which way round is better; of one achievement the most steps. At most 1,000 deeds wait.
- **A damaged file is told.** `open` says `Damaged` and leaves the file; `Outbox::forget` removes it.

## What it is not

- **Not a proof that a score was won.** Google believes the game on the player's device, and so does this crate.
- **Not the time of the score.** Google counts a score for the day and the week in which it arrives, as far as its pages say; one from the outbox arrives later.
- **Not the saves of a game.** Those are in [`cloud-save`](../cloud-save/README.md).
- **One process for one outbox.** The locks are in memory.
- **No other service yet.** Apple, Microsoft and Steam are tracked in [#1436](https://github.com/openrattleorg/rattle/issues/1436), [#1437](https://github.com/openrattleorg/rattle/issues/1437) and [#1438](https://github.com/openrattleorg/rattle/issues/1438).
- **Tested, not proved, and with no outside review.** It has never run against the real Google: `stack/test.sh games` uses a stand-in on this machine that was written from Google's pages. `stack/controls.py games` plants a bug in each guard and requires that its test fails.
