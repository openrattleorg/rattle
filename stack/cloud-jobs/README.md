# cloud-jobs

Jobs that a cloud keeps or starts, for apps that run on more than one machine
or not all the time ([#1426](https://github.com/openrattleorg/rattle/issues/1426)).
Jobs and schedules inside one server are in [`jobs`](../jobs/README.md).

- `sqs` (Amazon SQS), `pubsub` (Google Cloud Pub/Sub), `azure` (Azure Queue
  Storage) and `oracle` (Oracle Cloud Queue) send jobs to a queue, and run those
  that are in it. The calls are the same.
- `schedule` checks that a request to run a job on a schedule comes from Google
  Cloud Scheduler, an Azure Logic Apps workflow, or Amazon EventBridge.

## Read this first

This is plain Rust, **tested and not proved**, and it has had **no outside
review**. It was **never run against a real service**: the tests have queues
of their own that do what the documentation says, and tokens signed with a
key of their own.

## A queue

```rust
let queue = Queue::new("https://sqs.eu-central-1.amazonaws.com/123456789012/mail", "eu-central-1", Keys::from_env()?, roots)?;
queue.send("welcome 42", Duration::ZERO)?;

// On a thread, or on another machine:
while !stop() {
    match queue.work(Duration::from_secs(20), &done, |job| send_mail(&job.body)) {
        Ok(_) => {}
        Err(error) => { log(&error); std::thread::sleep(Duration::from_secs(5)); }
    }
}
```

`done` remembers which jobs were done (the trait `Once`): a table in a
database, or `Recent` with one machine only.

With another cloud only the first line changes:

```rust
let queue = pubsub::Queue::new("my-project", "mail", "mail-app", tokens, roots)?;
let queue = azure::Queue::new("myaccount", "mail", Arc::new(azure::tokens_of_this_machine()), roots)?;
let queue = oracle::Queue::new(messages_endpoint, "ocid1.queue.oc1..", Signer::new(key_id, private_key)?, roots)?;
```

`tokens` are those of [`google-storage`](../google-storage/README.md): of the
machine's service account, or of a key file. What the clouds do not share:

| | Longest job | Delay on `send` | Longest `hold` | Wait after a failure |
| --- | --- | --- | --- | --- |
| `sqs` | 1 MiB | 15 minutes | 12 hours | doubles up to an hour |
| `pubsub` | 7 MB | none, `send` refuses it | 10 minutes | doubles up to 10 minutes, if the subscription has a dead-letter topic; without one the service does not count, and each wait is the first |
| `azure` | 48 KiB | 6 days | 7 days | doubles up to an hour |
| `oracle` | 256 KB | none, `send` refuses it | 12 hours | doubles up to an hour |

For Azure this is Queue Storage and not Service Bus: a failed job can wait there
for as long as the app says, a job can be sent with a delay, the queue counts the
deliveries, and a storage account has it without anything else to set up. It has
no dead-letter queue, does not wait for a job by itself (so it is asked every
second), and drops a job after seven days.

## A schedule

### Google Cloud

Make the schedule in Google Cloud with an HTTP target, "Add OIDC token", a
service account, and the address of the job as the audience. Then:

```rust
let caller = Caller { audience: "https://app.example/tasks/daily", account: "113774264463038321964" };
match schedule::check(&request, &keys, now, &caller) {
    Ok(run) => { /* run the job; `run` is the same when it is asked for again */ }
    Err(forged) => { /* answer 401 */ }
}
```

`keys` are the ones at `schedule::KEYS`, read with `KeySet::from_json`.
`account` is the unique id of the service account, not its email address.

### Azure

Make a Logic Apps workflow with a recurrence and an HTTP action that signs in
with a managed identity. Set two things in the action: the audience, to the id
of an app registration that stands for this app (without it the token is one for
the management of the whole subscription, and should be sent to nobody), and the
header `X-Schedule-Run` to `@{workflow().run.name}`. Then:

```rust
let caller = AzureCaller { tenant, audience: app_registration, client: managed_identity };
let run = schedule::check_azure(&request, &keys, now, &caller)?;
```

`keys` are the ones at `schedule::azure_keys(tenant)`.

### AWS

EventBridge Scheduler does not call an address. It puts a message into an SQS
queue, and this is the better way: such a job needs no address that anyone can
reach, the policy of the queue says who may send, and `sqs` runs it like any
other. `<aws.scheduler.scheduled-time>` in the message names the run.

If it has to be a call, let the schedule send an event to a bus, and a rule there
to an API destination. AWS signs nothing then, it adds a secret from the
connection. `schedule::check_secret(&request, "X-Job-Key", secret)` compares it
in constant time, and lets nobody in with a secret of less than 32 bytes.

## The properties it keeps

Tested in `src/tests.rt` and `src/tests/clouds.rt`, the first four with each cloud:

- a job leaves the queue only after it succeeded, or if it was done before;
- one that fails or panics comes back after 10 seconds, then 20, then 40, up
  to an hour. Pub/Sub does it its own way, which the table above tells;
- one whose machine stops in the middle comes back after `hold`, five minutes
  if nothing else is said;
- one that the queue delivers twice runs once, as far as `Once` remembers. If
  `Once` cannot say, the job waits;
- a scheduled call needs a token that Google or Microsoft signed, for this app,
  for this account or identity and for now, or the whole shared secret. The `X-CloudScheduler` fields alone, which anyone
  can send, are not enough;
- another machine is asked over https only, and an access token that the service
  refuses is replaced once, not over and over;
- neither a job nor a key or token of the account is in `Debug` output or in an error.

## Limits

- A job can still run twice: when its machine stops after the job and before
  `Once` knows, when it takes longer than `hold` (`Queue::keep` gives it more
  time), or when it was sent twice because the answer to the first was lost.
- A job that always fails comes back until the queue drops it. Set a dead-letter
  queue there, where the cloud has one.
- Pub/Sub says that it deleted a job also when it was too late for that. The job
  can then come back.
- First-in-first-out queues with Amazon SQS only: give a group and a key against duplicates when sending (the same key within 5 minutes is the same job), and the order within a group is kept, also when a job fails. One job for each request. FIFO gives ordered *delivery*, not ordered *effects*: if a job runs past its visibility timeout, another worker may receive and complete it (and its successors) while the first worker is still running, so the first worker's late commit can happen after the next job's effects. To keep effects in order the destination must reject stale attempts (for example by checking an attempt or version before committing); `Once` alone does not do this.
- A token of the scheduler is good for up to an hour, for whoever has it. The
  shared secret of AWS is good until you change it.
- Azure Service Bus, and Azure identities that a user assigned (when a machine
  has several) are not here. Queues and schedules are
  made in the cloud, not by this crate.
