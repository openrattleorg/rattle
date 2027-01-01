# RattleDB design (proposal)

Everything here is open to change.

## Shape

| Part | What it is |
|---|---|
| `rattledb` server | A program you run; it keeps the data on disk and answers clients over TCP |
| `rattledb-client` crate | What a Rattle program uses to talk to the server |

## Data model

A keyspace holds tables. A table has a primary key made of a partition key, which decides where a row lives, and optional clustering columns, which order rows inside a partition.

## Wire protocol

The first version speaks a subset of the CQL binary protocol, version 4, so that existing CQL drivers and tools can talk to it: `STARTUP`, `OPTIONS`, `QUERY`, `PREPARE`, `EXECUTE`, `RESULT` and `ERROR`.

## Storage

Writes go to a commit log, then to an in-memory table that is flushed to sorted files on disk. Compaction merges those files in the background. After a crash, the commit log is replayed.

## Performance principles

| Idea | What it means here | When |
|---|---|---|
| One shard per processor core | Each core owns its own rows, log and memory, so cores never wait on each other's locks | From the first version, so it need not be rebuilt |
| Its own cache | The server decides what stays in memory instead of leaving it to the operating system | After the first version |
| Background work yields to queries | Flushing and compaction are throttled so reads and writes stay quick | After the first version |
| Bloom filters | A read skips sorted files that cannot hold its key | First version |
| More than one way to compact | Chosen per table: cheap writes, cheap reads or little spare disk | Later |

## Keeping a copy

| How | What can be lost if the server dies | When |
|---|---|---|
| Snapshot: the files copied to other storage | Everything written since the snapshot | First version |
| Commit log sent to other storage as it is written | What had not arrived yet, usually seconds | After the first version |
| A second and third server that copy each write | Nothing that was confirmed, if enough servers confirm before the client is told "saved" | Later |

## First version

| In | Left out for now |
|---|---|
| One node | Replication and clustering |
| Create table, insert, select by partition key, delete | Secondary indexes, joins, transactions |
| Text, integer, boolean and blob columns | Collections and user types |
| Sign in with a password over TLS | Roles and permissions |

## Steps

1. CQL frame codec, with tests that refuse malformed frames.
2. Commit log and recovery.
3. In-memory table, sorted files and compaction.
4. The queries of the first version.
5. The server, then the client crate.
6. Proofs, starting with the frame codec and recovery.

## Later

Replication across servers, with the number of copies that must confirm chosen by the client.
