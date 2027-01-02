# cloud-save

Saves that follow a person from one device to the next: a game's progress, an app's settings, a document. Issue: [#1434](https://github.com/openrattleorg/rattle/issues/1434). It is the shared interface that an app is written against, and four services behind it: your own server, with the people who sign in there through [`session`](../session/README.md), and, with no server of yours, the person's own Google Drive ([#1435](https://github.com/openrattleorg/rattle/issues/1435)), OneDrive ([#1437](https://github.com/openrattleorg/rattle/issues/1437)) or, from a Mac app, iCloud ([#1436](https://github.com/openrattleorg/rattle/issues/1436)).

On the server:

```rust
let folder = Arc::new(Folder::open(Path::new("/var/lib/game/saves"), Limits::default(), clock)?);
let who = cloud_save::by_session(keys, "__Host-session", policy, sessions, clock);  // or a function of your own
let router = cloud_save::routes(router, folder, who);
```

In the app:

```rust
let saves = Remote::new("https://game.example", ("Cookie", &session_cookie), options)?;

let versions = saves.load("slot-1")?;        // none, one, or several when devices saved at once
let seen = vec![versions[0].info.id.clone()];
let saved = saves.save("slot-1", &bytes, &seen)?;
if saved.conflict() {
    // Another device saved something this one has not seen. Load them all, let the
    // person choose or join them, and save the result with all of their ids as `seen`.
}
```

Or in the person's Google Drive, in the hidden folder that Drive has for each app:

```rust
// Where the access token comes from: ask at the start, and again when Drive says that it has ended.
let access = Bearer::new(move || match sign_in.renew(&kept.refresh_token(), now()) {
    Ok(token) => { kept.store(&token); Ok(Some(token.access_token)) }
    Err(openid::Error::TokenDenied(_)) => Ok(None),    // the person has to sign in again
    Err(error) => Err(format!("{error:?}")),           // not now: later
});
let saves = google::Drive::new(access, options);
```

The sign-in is the app's: ask it for the scope `google::SCOPE` (with [`openid`](../openid/README.md), whose `renew` gives the next access token; keep the refresh token that comes with it). With that scope the app reaches its own folder and no other file of the person.

The person's OneDrive takes the same, with `microsoft::SCOPE` and `microsoft::OneDrive::new(access, options)`.

A Mac app needs no sign-in for iCloud, since the person did that in System Settings:

```rust
let saves = apple::ICloud::new(None);    // the first container in the app's entitlements, or Some(id)
```

An app takes `&dyn Saves`, so where the saves are kept is one line of it. `Folder::of(person)` is the same interface on the server itself. A service that only keeps files needs the four calls of `apart::Files` and gets the rules below from `apart`.

## What it keeps

- **Nothing is lost in silence.** A save replaces the versions its device had seen and no other. When two devices saved at once, both versions stay and both devices find both. `delete` leaves what the device had not seen.
- **Sending a save again is safe.** When the answer was lost, the same call gives the same version, not a conflict, also when another device has gone on from it.
- **A cut upload changes nothing.** Each upload carries its SHA-256 (`Content-Digest`, RFC 9530), and a body that doesn't fit is refused. On the disk a save is written beside the old one, flushed and then renamed over it.
- **A person reaches only their own saves.** The person comes from the session, never from the address, so no address names another person's save.
- **Limits.** By default 256 KiB in a save and 16 slots; you set both, and a save has at most `server::MAX_BODY`. A slot holds at most 8 versions that wait for a choice. So one person takes at most size × slots × 8 of the disk, and what describes the versions.
- **A damaged file is told.** Each version is checked against its digest when it is read. A slot that doesn't fit is still in `list`, and `load`, `save` and `delete` say `Damaged` and leave it as it is.
- **The sign-in stays secret.** `Remote` takes `https://` only, and plain `http://` for this machine; it follows no redirect, and the cookie or token is in no error.
- **Another site can't save with the person's cookie.** A change needs the `Save-Seen` field, which a browser doesn't send for a page of another site unless your server allows it.

## In Google Drive

- **One file for each version, and one step that decides.** Drive has no lock and no change of two files at once. A new version is one upload, and the name of its file says which versions it took the place of: from the moment that it is there, those no longer count. Removing their files comes after, and what is cut short the next save does.
- **Sent again, made once.** The same save has the same name, so it is found when the first answer was lost, and its bytes are read and compared. A file that holds something else is made again. When Drive takes one upload twice, both files are one version.
- **The later of two hears of it.** The folder is listed again after the upload, so of two devices that save at once the later one gets `conflict()`, and both versions stay. Google's pages don't say that a new file is in the list at once; if it is late there, the other device hears of the conflict at its next `load`, and nothing is lost.
- **Offline is `Unavailable`.** Keep the bytes and `seen`, and call `save` again later. So are too many requests and a service that is down; a full Drive is `Full`, and an ended sign-in `NotSignedIn`.
- **An ended token is renewed once.** `client::bearer` asks your function for the next token after a 401 and sends that call again, once. The token goes in one header field, over `https://` only.
- **A damaged version can be deleted.** `load` says `Damaged`; `list` still gives its id for `delete`.
- **Limits.** `MAX_BYTES` in a save, 8 versions that wait for a choice, and 10,000 files in the folder: with more, every call is refused rather than a part of them shown.
- **What Google decides.** The person can't see the files in Drive, but can delete the app's data there, and then the saves are gone. They count in the person's storage.
- **Never run against the real Google.** The tests use a stand-in that was written from Google's pages.

## In OneDrive

The rules are those of Google Drive above; this is what differs.

- **A name is there once.** OneDrive is told to refuse a second file with the same name. When two requests bring the same save, the second is told that it is there, and its file is taken as the answer.
- **The person sees the folder**, in `Apps` in their OneDrive. They can rename, change and delete files there. What was changed is `Damaged`, a file with another name is not ours, and folders are left alone.
- **Deleted means the recycle bin.** What `delete` removes and what a save replaces goes there first.
- **A download has an address of its own.** OneDrive answers with an address that opens the file for whoever has it. It is asked at once, over `https://` only, without the token, and is in no error. `options.tls` needs the roots for that host too.
- **The list stays at one address.** Each page names the next one, and a page at another address is refused, since the token would go there.
- **Limits.** 50 pages of files in the folder, of 200 each when OneDrive fills them.
- **Never run against the real OneDrive.** The tests use a stand-in that was written from Microsoft's pages.

## In iCloud

The rules are those of Google Drive above; this is what differs. `examples/icloud.rt` is a small program that lists, loads and saves.

- **It needs a signed app.** Apple opens a container only to an app with an App ID and a container from an Apple developer account, signed with a provisioning profile and the entitlements `com.apple.developer.icloud-services` (with `CloudDocuments`), `com.apple.developer.icloud-container-identifiers` and `com.apple.developer.ubiquity-container-identifiers`. An unsigned program, or one whose signature names no developer, can't use any of it: every call is `Refused`, and the text says that the entitlements are missing. Writing them into such a signature doesn't help, since macOS then ends the program when it starts.
- **A call stays with one person.** When another person signs in to iCloud before a call is done, it stops with `Unavailable`: a save never lands in, or leaves, the iCloud of someone else. The next call is for who is signed in then, so load again before you save.
- **Not signed in is an answer.** When nobody is signed in to iCloud, or iCloud Drive is off, every call is `NotSignedIn`. When the container is closed to the app, it is `Refused` with the container's id.
- **A save is made when it is on this Mac.** It works without a network, and the system sends it later. `uploaded()` says whether iCloud has everything, and is `Full` when the person's iCloud has no room left.
- **A conflict can be heard later.** A device sees what has arrived there. Two devices that saved without a network both answer without `conflict()`; once the files have arrived, both find both versions, and nothing is lost.
- **A save that is only in iCloud is fetched** when it is loaded, and when the same save is sent again. Without a network that is `Unavailable`, and every other save works: a list fetches nothing.
- **No limit on the number of files** in the folder. `MAX_BYTES` and the 8 versions hold.
- **Files are read and written in turn with the system**, through its file coordination, and a new one is written beside its place and renamed.
- **The person doesn't see the folder**: it is `saves` in the container, outside `Documents`. They can delete the app's data in the settings of iCloud, and then the saves are gone.
- **The date is that of the file**, by the clock of the device that wrote it. It only orders the versions.
- **Not from the thread that draws.** Opening the container and fetching a save can take a while.
- **Never run against the real iCloud.** The tests use a stand-in that was written from Apple's pages, the system's own file coordination on files of this Mac, and what the real system tells a program without entitlements.

The example can be built once there is a Rattle compiler for macOS. Until it is in an app that is signed with the entitlements, it says that they are missing.

## What it is not

- **Not a merge.** A save is bytes to this crate. Only the app or the person can join two of them.
- **One process for one folder.** The locks are in memory. With several servers, send each person to the same one.
- **Not encrypted on the disk, and not a backup.** Whoever reads the folder reads the saves. A damaged slot needs you: put back its file from a backup, or remove it.
- **No limit on how often.** Put [`middleware`](../middleware/README.md)'s limit in front of the routes.
- **Not the saves of Play Games.** Google's web API only reads those, so an app without Google's Android library can't make one.
- **Not the saves of Game Center**, which are files in the person's iCloud too, by another way in. Tracked in [#1436](https://github.com/openrattleorg/rattle/issues/1436).
- **iCloud from a Mac only.** An iPhone app isn't covered.
- **No other service yet.** Steam is tracked in [#1438](https://github.com/openrattleorg/rattle/issues/1438).
- **Tested, not proved, and with no outside review.** `stack/test.sh cloud-save` runs two devices against a real server with real sessions and files, and against stand-ins for Drive, OneDrive and iCloud on this machine. `stack/controls.py cloud-save` plants a bug in each guard and requires that its test fails.
