# google

Clients for Google Cloud APIs, over the HTTPS client of this stack: Cloud Firestore, BigQuery and Pub/Sub. Firestore and BigQuery can be tried without a billing account. Cloud Storage has a crate of its own, [`google-storage`](../google-storage/README.md).

```rust
use google::{bigquery, firestore, Google};

let google = Google::new("my-project", &token, client::Options { tls: Some(roots), ..Default::default() })?;

let note = vec![("text".to_string(), firestore::Field::String("hello".to_string()))];
firestore::put(&google, "notes", "n1", &note)?;
let found = firestore::get(&google, "notes", "n1")?; // Some(fields), or None
firestore::delete(&google, "notes", "n1")?;

let who = [("who", bigquery::Parameter::String("ada".to_string()))];
let rows = bigquery::query(&google, "SELECT @who AS name", &who, 100_000_000)?;
```

## Tokens

Every request carries an OAuth access token.

| Where the program runs | How |
|---|---|
| On Google Cloud | `Google::with_tokens(project, Arc::new(Tokens::of_this_machine()), options)` with the `Tokens` of [`google-storage`](../google-storage/README.md): the metadata server of the machine gives the token of its service account, and a new one is fetched before it ends |
| Elsewhere, with a key file | The same with the `Tokens` that `google-storage` makes from the key file of a service account |
| Elsewhere, to try it | `Google::new(project, token, options)` with a token from `gcloud auth print-access-token`. It lasts about an hour and is not renewed |

If a service refuses a token before its end, the request goes out once more with a new one. A token is never printed: `Debug` leaves it out and no error holds it, or the body of an answer.

## Pub/Sub

```rust
use google::pubsub;

let id = pubsub::publish(&google, "jobs", b"resize 42", &[("kind", "image")])?;
for message in pubsub::pull(&google, "jobs-worker", 10)? {
    // .. do the work of message.data ..
    pubsub::acknowledge(&google, "jobs-worker", &[&message.ack_id])?;
}
```

A message is delivered at least once: one that is not acknowledged before the deadline of its subscription comes again, so the work has to stand being done twice. `create_topic`, `create_subscription` and their `delete_` calls manage what is published to and pulled from. Names have 3 to 255 letters, digits, `-`, `_` and `.`, from a letter on. `pull` gets the data in base64, a third longer, and its whole answer has to fit in `Options::max_body`: with the default of 10 MiB, a message over about 7.8 MB can be published but not pulled until that is raised.

The requests and the answers are tested against a scripted server on the same machine. The authors of these clients ran them against the real services with a check program that is not in this repository: in December 2026 `put`, `get` and `delete` of Firestore, a BigQuery statement, and `publish`, `pull` and `acknowledge` passed. Nobody has yet tried to make or delete a topic or a subscription there with this client.

## What is not here

| API | Not done |
|---|---|
| Firestore | other databases than `(default)`, queries, transactions, listing, updating some fields only, fields of other types than string, integer and boolean (reading one is an error), IDs that need escaping in a path |
| Pub/Sub | push subscriptions, ordering keys, filters, dead-letter topics, exactly-once delivery, changing a deadline, several messages in one publish |
| BigQuery | loading and streaming data, jobs other than one statement, nested and repeated values (reading one is an error), parameters of other types than `STRING`, `INT64` and `BOOL` |

At most 10,000 rows are read, and a statement may take 60 requests, each of which waits up to 10 seconds for its job.
