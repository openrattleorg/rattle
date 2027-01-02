# Kafka protocol

The crate writes client requests and reads broker responses. It also reads and
writes uncompressed magic-2 record batches. Everything takes or returns bytes.

| API | Version |
| --- | --- |
| ApiVersions | 3, with the v0 response header and the legacy error-35 body accepted |
| Metadata | 9 |
| Produce | 9 |
| Fetch | 12 |
| ListOffsets | 6, the flexible version for Kafka 2.8 |

Use `messages::encode_request` with a request value, correlation id and optional
client id. Feed incoming chunks to `FrameReader::push` and advance by its consumed
count. Pass each completed payload and the expected correlation id to
`messages::decode_response::<RequestType>`. Use the same `Limits` for the frame
reader and response decoder. The byte limit excludes the four-byte frame prefix.
The element limit covers entries in nested arrays, tags and record batches.

Use `records::encode_batch` to make bytes for Produce from nonempty batches.
Fetch returns decoded batches or a record error in each partition. Broken
response framing and exhausted entry limits fail the whole response. The
decoder verifies the CRC-32C before reading records and discards a final
partial batch. A control batch, which a broker writes at the end of a
transaction, comes without entries.
`RecordBatch::next_offset` says where to fetch next, also after such a batch.
A batch can begin before the offset you asked for: skip those records. Use `RecordBatch::offset` and `RecordBatch::timestamp` to turn
each record's deltas into absolute values. Fetch issues full read-uncommitted
requests, and ListOffsets looks up the earliest, latest or a given timestamp.
For Produce requests with zero acknowledgments, the broker sends no response.

The tests compare hand-written examples byte by byte, and decode whole answers
that were recorded from Apache Kafka 4.1.0: also two errors and a transaction
that its Java client wrote.

For TCP and TLS connections, use [`kafka-client`](../kafka-client/README.md).

## Not here yet

Sign-in, consumer groups, idempotent producers, compression, transactions and
incremental fetch sessions.
