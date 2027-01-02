# monitoring

Cloud logs and metrics ingestion for Google Cloud Monitoring, AWS CloudWatch,
and Azure Monitor, built on `crypto`, `datetime`, `json`, `client` and
`object_store`.

## Read this first

This is plain Rust, **tested and not proved**, and it has had **no outside
review**. All three cloud clients are tested over loopback sockets against
scripted fake servers. Its author sent one
metric point and one log event to CloudWatch in December 2026 and read both
back; that program is not in this repository. The Google and Azure clients have
not been run against live endpoints.

Endpoints must use `https://`; plain `http://` is refused unless the host is a
loopback address (`localhost`, `127.0.0.1`, or `[::1]`) for local testing.

OCI Monitoring is not included: its requests are signed with RSA.

## What is here

| Module | What it owns |
|---|---|
| `point` | `MetricPoint`, `LogEntry`, `Severity`, size limits, CloudWatch `StandardUnit` allowlist (`CLOUDWATCH_UNITS`, `validate_cloudwatch_unit`), endpoint scheme validation (`build_endpoint_url`), and input validation (`validate_name`, `validate_segment`, `validate_point`, `validate_points`, `validate_log`). |
| `error` | `Error` and `ServerError`, with the name that the service gives the error (such as `PERMISSION_DENIED`) and its message, read from JSON, or from the XML of `PutMetricData`. |
| `gcp` | `GcpClient::write_time_series` (`POST /v3/projects/{p}/timeSeries` with `global` monitored resource) and `format_log_line` for Cloud Logging JSON lines. |
| `aws` | `AwsClient::put_metric_data`, `AwsClient::put_log_events` (signed via `object_store::sigv4::sign`), and `format_emf` (capped at 100 metrics) for CloudWatch Embedded Metric Format. |
| `azure` | `AzureClient::ingest_logs` (`POST /dataCollectionRules/{dcr}/streams/{stream}?api-version=2023-01-01`), `AzureClient::send_custom_metric` (`POST /{resource_id}/metrics`), and `format_custom_metric`. |

## Provider notes

- **AWS CloudWatch Logs (`put_log_events`)**: the target log group and log
  stream must already exist before calling `put_log_events`. Events must be in
  non-decreasing chronological order and span at most 24 hours (`86_400_000`
  ms). CloudWatch answers 200 also when it drops events that are too old (14
  days, or the log group's retention) or too new (2 hours ahead):
  `put_log_events` then gives `Error::Rejected`, with how many it dropped at
  each end of the batch. It stored the others, so don't send those again.
- **Temporary AWS credentials (STS)**: both calls send the session token as
  `X-Amz-Security-Token` and sign it.
- **Azure Monitor (`ingest_logs` / `send_custom_metric`)**: for `ingest_logs`,
  the Data Collection Rule (DCR) stream declaration or KQL transformation must
  declare the `TimeGenerated`, `Severity`, and `Message` columns. For
  `send_custom_metric`, configure the regional metrics endpoint
  (`https://<region>.monitoring.azure.com`) with a Bearer token scoped for
  `https://monitoring.azure.com/`.

## The properties it keeps

Tested in `src/tests.rt`:

- non-loopback `http://` endpoints are refused while `https://` and loopback
  `http://` (`localhost`, `127.0.0.1`, `[::1]`) are accepted;
- empty names, control characters, path traversal segments, non-finite metric
  values, duplicate metric names in a batch, invalid CloudWatch `StandardUnit`
  values, EMF batches over 100 metrics, unsorted or >24h `put_log_events`
  batches, invalid signing dates, and oversized batches/messages are refused
  before anything is sent;
- tokens and credentials are redacted in `Debug`;
- each cloud client sends the documented path, headers, and required JSON or
  query keys, and parses server error responses into `Error::Server`.
