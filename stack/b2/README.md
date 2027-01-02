# b2

Backblaze B2 from a server, over its native API: put, get, list and delete the files of one bucket, with an application key. Tracking: [#70](https://github.com/openrattleorg/rattle/issues/70).

**It has not run against the real service yet**, only against a server in its tests that answers as the service's documentation says.

The service also speaks the S3 API, which [`object-store`](../object-store/README.md) does. Take that one for code that may move to another service. This one speaks the service's own calls: it compares a download with the service's checksum where there is one, and can delete a single version of a file.

| Module | What | Notes |
|---|---|---|
| `bucket` | `Bucket`, `File`, `Object`, `Page` | `put`, `get`, `list`, `delete` |
| `account` | `Key` | Signs in and keeps the token |
| `upload` | nothing public | Keeps the addresses that take uploads |

```rust
let key = Key::new(&id, &secret)?;
let bucket = Bucket::new("my-bucket", key, Options { tls: Some(roots), ..Options::default() })?;
let written = bucket.put("reports/may.csv", &data, "text/csv")?;
let object = bucket.get("reports/may.csv")?;
let page = bucket.list("reports/", None)?; // then page.next, until it is None
bucket.delete(&written.name, &written.id)?;
```

Keep one `Bucket` for the whole program, and call it from as many threads as you like: it signs in at the first call and then once in 23 hours. Give the key the one bucket that it needs. A key for all buckets works too, and costs one more request at each sign-in.

## Rules

| Rule | How |
|---|---|
| The key and the tokens stay secret | `Debug` and the errors never show one. They go out over `https` only, or to this machine for a test server, and the same holds for the addresses that the service names |
| A token is replaced when that helps | An hour before its end, and once when the service says that it has ended. A key that may not do something is `Forbidden`, with no new sign-in |
| Cut or changed data is an error | Upload: the SHA-1 goes along, and the answer has to name the same one, the same size and the same name. Download: the data has to have the SHA-1 that comes along, if one does |
| A name reaches one file | It is encoded, and one with a `.` or `..` between its slashes is refused |
| Memory has a limit | No file over `Options::max_body`, to read or to write |

The service has no checksum of a file that was uploaded in parts, by another program. `Object::checked` is `false` for it, and `File::sha1` is `None`.

The SHA-1 finds damage on the way. It is no proof of who made the file, since two files with the same SHA-1 can be made on purpose.

## Versions

The service keeps every version of a file. A `put` under a name that is taken adds one, and `delete` removes the one whose `id` it is given; then the version before it is the newest. The bucket's lifecycle rules can remove old ones by themselves. Without them they are kept, and paid for.

## Trying again

An upload goes to an address that the service gives out, and the service asks its callers to take another one when that is busy or gone. `put` does so, three times at most, each with the time of `Options::timeout`. If the data arrived and only the answer was lost, the bucket has two equal versions afterwards.

Nothing else is tried again but a token that has ended. `Busy` says how long to wait if the service said so. `CapReached` needs somebody to look at the account. After `Connection`, `Unreadable` and `Damaged` a `put` or `delete` may have been done or not; both can be repeated, and a repeated `delete` is then `NotFound`.

## What it does not do

- **Uploads in parts**: a file is in memory as a whole. The service takes up to 5 GB this way.
- **Making and changing buckets and keys, hiding and copying files, older versions in a list, and links that let others read a file.**

## Tests

`stack/test.sh b2`. All calls run against a scripted server on this machine, which records what it was sent. Further tests give it ended and refused tokens, busy and closed upload addresses, changed data, hostile names, addresses and answers, and a secret sent back in an error. Bugs are planted by `stack/controls.py b2`.
