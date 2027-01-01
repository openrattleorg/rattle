//! Tests for `monitoring`: loopback fake-server exchanges for GCP, AWS and
//! Azure, required request-body schema checks, endpoint scheme validation,
//! structured log and metric formatters, input validation, and secret redaction.

use crate::aws::{format_emf, AwsClient, AwsConfig, MAX_EMF_METRICS};
use crate::azure::{format_custom_metric, AzureClient, AzureConfig};
use crate::error::{parse_server_error, Error};
use crate::gcp::{format_log_line, GcpClient, GcpConfig};
use crate::point::{
    build_endpoint_url, LogEntry, MetricPoint, Severity, MAX_BATCH, MAX_BODY, MAX_MESSAGE, MAX_NAME,
};
use datetime::zone::Offset;
use datetime::DateTime;
use object_store::sigv4::{self, Credentials, Date, Header};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::thread::JoinHandle;

fn sample_time() -> DateTime {
    DateTime::from_unix(1_700_000_000, 0, Offset::UTC).unwrap()
}

fn time_at(unix_secs: i64) -> DateTime {
    DateTime::from_unix(unix_secs, 0, Offset::UTC).unwrap()
}

fn sample_date() -> Date {
    Date { year: 2026, month: 4, day: 15, hour: 12, minute: 30, second: 0 }
}

fn sample_point() -> MetricPoint {
    MetricPoint {
        name: "http_requests_total".to_string(),
        value: 42.5,
        unit: "Count".to_string(),
        timestamp: sample_time(),
    }
}

fn sample_log() -> LogEntry {
    LogEntry {
        severity: Severity::Warning,
        message: "disk usage high".to_string(),
        timestamp: sample_time(),
    }
}

fn http_endpoint(addr: SocketAddr) -> String {
    format!("http://{addr}")
}

fn fake_server(response: Vec<u8>) -> (SocketAddr, JoinHandle<Vec<u8>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let thread = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream.set_nodelay(true).unwrap();
        let mut request = Vec::new();
        let mut byte = [0u8; 1];
        while !request.ends_with(b"\r\n\r\n") {
            if stream.read_exact(&mut byte).is_err() {
                break;
            }
            request.push(byte[0]);
        }
        let lower = String::from_utf8_lossy(&request).to_lowercase();
        let length = lower
            .split("content-length: ")
            .nth(1)
            .and_then(|s| s.split("\r\n").next())
            .and_then(|s| s.trim().parse::<usize>().ok())
            .unwrap_or(0);
        if length > 0 {
            let mut body = vec![0u8; length];
            stream.read_exact(&mut body).unwrap();
            request.extend_from_slice(&body);
        }
        stream.write_all(&response).unwrap();
        request
    });
    (address, thread)
}

fn ok_response() -> Vec<u8> {
    b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}".to_vec()
}

fn assert_has_keys(obj: &json::Value, keys: &[&str], context: &str) {
    for key in keys {
        assert!(obj.get(key).is_some(), "{context}: missing required key `{key}`");
    }
}

// ---- Endpoint scheme validation ----

#[test]
fn endpoint_allows_https_and_loopback_http_but_refuses_non_loopback_http() {
    assert_eq!(
        build_endpoint_url("https://monitoring.googleapis.com", "/v3/projects/p/timeSeries").unwrap(),
        "https://monitoring.googleapis.com/v3/projects/p/timeSeries"
    );
    assert_eq!(
        build_endpoint_url("https://monitoring.us-east-1.amazonaws.com/", "/").unwrap(),
        "https://monitoring.us-east-1.amazonaws.com/"
    );
    assert_eq!(
        build_endpoint_url("http://127.0.0.1:8080", "/").unwrap(),
        "http://127.0.0.1:8080/"
    );
    assert_eq!(
        build_endpoint_url("http://localhost:8080", "/").unwrap(),
        "http://localhost:8080/"
    );
    assert_eq!(
        build_endpoint_url("http://[::1]:8080", "/").unwrap(),
        "http://[::1]:8080/"
    );

    for bad in [
        "http://monitoring.googleapis.com",
        "http://10.0.0.1:8080",
        "monitoring.googleapis.com",
        "ftp://monitoring.googleapis.com",
        "https://monitoring.googleapis.com/extra",
        "",
    ] {
        assert!(
            matches!(build_endpoint_url(bad, "/"), Err(Error::BadInput(_))),
            "expected BadInput for endpoint `{bad}`"
        );
    }

    let gcp = GcpClient::new(GcpConfig::new(
        "http://monitoring.googleapis.com",
        "my-project",
        "tok-not-a-secret",
    ));
    assert!(matches!(gcp.write_time_series(&[sample_point()]), Err(Error::BadInput(_))));

    let aws = AwsClient::new(AwsConfig {
        endpoint: "http://monitoring.us-east-1.amazonaws.com".to_string(),
        region: "us-east-1".to_string(),
        namespace: "Rattle/App".to_string(),
        credentials: Credentials::new("AKID-not-a-secret", "secret-not-a-secret"),
    });
    assert!(matches!(aws.put_metric_data(&[sample_point()], &sample_date()), Err(Error::BadInput(_))));
    assert!(matches!(
        aws.put_log_events("/rattle/app", "stream-1", &[sample_log()], &sample_date()),
        Err(Error::BadInput(_))
    ));

    let azure = AzureClient::new(AzureConfig::new(
        "http://eastus.monitoring.azure.com",
        "dcr-1",
        "Custom-Logs_CL",
        "tok-not-a-secret",
    ));
    assert!(matches!(azure.ingest_logs(&[sample_log()]), Err(Error::BadInput(_))));
    assert!(matches!(
        azure.send_custom_metric("/subscriptions/s/resourceGroups/r", "Rattle/M", &sample_point()),
        Err(Error::BadInput(_))
    ));
}

// ---- GCP Cloud Monitoring & Cloud Logging ----

#[test]
fn gcp_write_time_series_posts_expected_path_and_required_schema() {
    let (addr, thread) = fake_server(ok_response());
    let cfg = GcpConfig::new(&http_endpoint(addr), "my-gcp-project", "gcp-token-not-a-secret");
    let client = GcpClient::new(cfg);
    client.write_time_series(&[sample_point()]).unwrap();

    let raw = String::from_utf8(thread.join().unwrap()).unwrap();
    assert!(raw.starts_with("POST /v3/projects/my-gcp-project/timeSeries HTTP/1.1\r\n"), "{raw}");
    assert!(raw.contains("Authorization: Bearer gcp-token-not-a-secret\r\n"), "{raw}");
    let (_, body) = raw.split_once("\r\n\r\n").unwrap();
    let parsed = json::decode(body).unwrap();
    assert_has_keys(&parsed, &["timeSeries"], "gcp body");
    let json::Value::Array(items) = parsed.get("timeSeries").unwrap() else {
        panic!("timeSeries must be an array");
    };
    assert_eq!(items.len(), 1);
    let ts = &items[0];
    assert_has_keys(ts, &["metric", "resource", "points"], "gcp timeSeries[0]");
    assert_eq!(
        ts.get("metric").unwrap().get("type").and_then(|v| v.as_str()),
        Some("custom.googleapis.com/http_requests_total")
    );
    let resource = ts.get("resource").unwrap();
    assert_has_keys(resource, &["type", "labels"], "gcp resource");
    assert_eq!(resource.get("type").and_then(|v| v.as_str()), Some("global"));
    assert_eq!(
        resource.get("labels").unwrap().get("project_id").and_then(|v| v.as_str()),
        Some("my-gcp-project")
    );
    let json::Value::Array(pts) = ts.get("points").unwrap() else {
        panic!("points must be an array");
    };
    assert_eq!(pts.len(), 1);
    assert_has_keys(&pts[0], &["interval", "value"], "gcp points[0]");
    assert_eq!(
        pts[0].get("interval").unwrap().get("endTime").and_then(|v| v.as_str()),
        Some(sample_time().rfc3339().as_str())
    );
    assert_eq!(
        pts[0].get("value").unwrap().get("doubleValue").and_then(|v| v.as_f64()),
        Some(42.5)
    );
}

#[test]
fn gcp_duplicate_metric_names_are_refused() {
    let gcp = GcpClient::new(GcpConfig::new(
        "http://127.0.0.1:1",
        "my-gcp-project",
        "gcp-token-not-a-secret",
    ));
    let p1 = sample_point();
    let mut p2 = sample_point();
    p2.value = 99.0;
    assert!(matches!(gcp.write_time_series(&[p1, p2]), Err(Error::BadInput(_))));
}

#[test]
fn gcp_format_log_line_produces_structured_json() {
    let line = format_log_line(&sample_log()).unwrap();
    let parsed = json::decode(&line).unwrap();
    assert_has_keys(&parsed, &["severity", "message", "timestamp"], "gcp log line");
    assert_eq!(parsed.get("severity").and_then(|v| v.as_str()), Some("WARNING"));
    assert_eq!(parsed.get("message").and_then(|v| v.as_str()), Some("disk usage high"));
    assert_eq!(
        parsed.get("timestamp").and_then(|v| v.as_str()),
        Some(sample_time().rfc3339().as_str())
    );
}

// ---- AWS CloudWatch & EMF ----

#[test]
fn aws_put_metric_data_signs_with_sigv4_and_sends_form_body() {
    let (addr, thread) = fake_server(ok_response());
    let cfg = AwsConfig {
        endpoint: http_endpoint(addr),
        region: "us-east-1".to_string(),
        namespace: "Rattle/App".to_string(),
        credentials: Credentials::new("AKID-not-a-secret", "secret-key-not-a-secret"),
    };
    let client = AwsClient::new(cfg);
    client.put_metric_data(&[sample_point()], &sample_date()).unwrap();

    let raw = String::from_utf8(thread.join().unwrap()).unwrap();
    assert!(raw.starts_with("POST / HTTP/1.1\r\n"), "{raw}");
    assert!(
        raw.contains(
            "Authorization: AWS4-HMAC-SHA256 Credential=AKID-not-a-secret/20260415/us-east-1/monitoring/aws4_request"
        ),
        "{raw}"
    );
    assert!(raw.contains("x-amz-date: 20260415T123000Z\r\n"), "{raw}");
    let (_, body) = raw.split_once("\r\n\r\n").unwrap();
    for expected in [
        "Action=PutMetricData",
        "Version=2010-08-01",
        "Namespace=Rattle%2FApp",
        "MetricData.member.1.MetricName=http_requests_total",
        "MetricData.member.1.Value=42.5",
        "MetricData.member.1.Timestamp=",
        "MetricData.member.1.Unit=Count",
    ] {
        assert!(body.contains(expected), "missing `{expected}` in `{body}`");
    }
}

#[test]
fn aws_put_log_events_signs_with_sigv4_and_sends_required_schema() {
    let (addr, thread) = fake_server(ok_response());
    let cfg = AwsConfig {
        endpoint: http_endpoint(addr),
        region: "us-west-2".to_string(),
        namespace: "Rattle/App".to_string(),
        credentials: Credentials::new("AKID-not-a-secret", "secret-key-not-a-secret"),
    };
    let client = AwsClient::new(cfg);
    let e1 = LogEntry { severity: Severity::Info, message: "first".to_string(), timestamp: time_at(1_700_000_000) };
    let e2 = LogEntry { severity: Severity::Warning, message: "second".to_string(), timestamp: time_at(1_700_086_400) };
    client
        .put_log_events("/rattle/app", "instance-1", &[e1, e2], &sample_date())
        .unwrap();

    let raw = String::from_utf8(thread.join().unwrap()).unwrap();
    assert!(raw.contains("X-Amz-Target: Logs_20140328.PutLogEvents\r\n"), "{raw}");
    assert!(
        raw.contains(
            "Authorization: AWS4-HMAC-SHA256 Credential=AKID-not-a-secret/20260415/us-west-2/logs/aws4_request"
        ),
        "{raw}"
    );
    let (_, body) = raw.split_once("\r\n\r\n").unwrap();
    let parsed = json::decode(body).unwrap();
    assert_has_keys(&parsed, &["logGroupName", "logStreamName", "logEvents"], "aws put_log_events");
    assert_eq!(parsed.get("logGroupName").and_then(|v| v.as_str()), Some("/rattle/app"));
    assert_eq!(parsed.get("logStreamName").and_then(|v| v.as_str()), Some("instance-1"));
    let json::Value::Array(events) = parsed.get("logEvents").unwrap() else {
        panic!("logEvents must be an array");
    };
    assert_eq!(events.len(), 2);
    assert_has_keys(&events[0], &["timestamp", "message"], "aws logEvents[0]");
}

#[test]
fn aws_put_log_events_refuses_unsorted_and_over_24h_batches() {
    let aws = AwsClient::new(AwsConfig {
        endpoint: "http://127.0.0.1:1".to_string(),
        region: "us-east-1".to_string(),
        namespace: "Rattle/App".to_string(),
        credentials: Credentials::new("AKID-not-a-secret", "secret-not-a-secret"),
    });

    let later = LogEntry { severity: Severity::Info, message: "later".to_string(), timestamp: time_at(1_700_000_010) };
    let earlier = LogEntry { severity: Severity::Info, message: "earlier".to_string(), timestamp: time_at(1_700_000_000) };
    assert!(matches!(
        aws.put_log_events("/rattle/app", "stream-1", &[later, earlier], &sample_date()),
        Err(Error::BadInput(_))
    ));

    let start = LogEntry { severity: Severity::Info, message: "start".to_string(), timestamp: time_at(1_700_000_000) };
    let too_late = LogEntry { severity: Severity::Info, message: "too late".to_string(), timestamp: time_at(1_700_086_401) };
    assert!(matches!(
        aws.put_log_events("/rattle/app", "stream-1", &[start, too_late], &sample_date()),
        Err(Error::BadInput(_))
    ));

    // The span is counted from the first event, not from the one before.
    let every_13h = [0, 13, 26].map(|hours| LogEntry { timestamp: time_at(1_700_000_000 + hours * 3600), ..sample_log() });
    assert!(matches!(
        aws.put_log_events("/rattle/app", "stream-1", &every_13h, &sample_date()),
        Err(Error::BadInput(_))
    ));
}

#[test]
fn aws_put_log_events_takes_events_of_the_same_moment() {
    let (addr, thread) = fake_server(ok_response());
    let aws = AwsClient::new(AwsConfig {
        endpoint: http_endpoint(addr),
        region: "us-east-1".to_string(),
        namespace: "Rattle/App".to_string(),
        credentials: Credentials::new("AKID-not-a-secret", "secret-not-a-secret"),
    });
    let sent = aws.put_log_events("/rattle/app", "stream-1", &[sample_log(), sample_log()], &sample_date());
    assert_eq!(sent, Ok(()));
    thread.join().unwrap();
}

#[test]
fn aws_put_log_events_says_which_events_were_dropped() {
    // The answer has status 200, whatever was dropped. The ends are exclusive, the start is inclusive.
    let dropped = |too_old, too_new| Err(Error::Rejected { too_old, too_new });
    for (info, expected) in [
        (r#"{"tooOldLogEventEndIndex":1}"#, dropped(1, 0)),
        (r#"{"expiredLogEventEndIndex":2}"#, dropped(2, 0)),
        (r#"{"tooOldLogEventEndIndex":1,"expiredLogEventEndIndex":2,"tooNewLogEventStartIndex":4}"#, dropped(2, 1)),
        (r#"{"tooNewLogEventStartIndex":3}"#, dropped(0, 2)),
        (r#"{"tooOldLogEventEndIndex":2,"expiredLogEventEndIndex":1}"#, dropped(2, 0)),
        (r#"{"tooNewLogEventStartIndex":0}"#, dropped(0, 5)),
        // The two may touch, and then no event was stored. An answer in which they overlap makes no sense.
        (r#"{"tooOldLogEventEndIndex":2,"tooNewLogEventStartIndex":2}"#, dropped(2, 3)),
        (r#"{"tooOldLogEventEndIndex":4,"tooNewLogEventStartIndex":2}"#, Err(Error::Client("overlapping CloudWatch rejection ranges"))),
        (r#"{"tooOldLogEventEndIndex":9}"#, dropped(5, 0)),
        (r#"{"tooOldLogEventEndIndex":0,"tooNewLogEventStartIndex":5}"#, Ok(())),
        ("null", Ok(())),
        ("{}", Ok(())),
    ] {
        let body = format!(r#"{{"nextSequenceToken":"1","rejectedLogEventsInfo":{info}}}"#);
        let answer = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{body}", body.len());
        let (addr, thread) = fake_server(answer.into_bytes());
        let aws = AwsClient::new(AwsConfig {
            endpoint: http_endpoint(addr),
            region: "us-east-1".to_string(),
            namespace: "Rattle/App".to_string(),
            credentials: Credentials::new("AKID-not-a-secret", "secret-not-a-secret"),
        });
        let entries = [0, 1, 2, 3, 4].map(|n| LogEntry { timestamp: time_at(1_700_000_000 + n), ..sample_log() });
        assert_eq!(aws.put_log_events("/rattle/app", "stream-1", &entries, &sample_date()), expected, "{info}");
        thread.join().unwrap();
    }
    let text = Error::Rejected { too_old: 2, too_new: 1 }.to_string();
    assert_eq!(text, "log events not stored: the first 2 (too old) and the last 1 (too new)");
}

/// Signs again what the server received, as AWS does, and compares: a header that was
/// signed and not sent, or a target or body that is not the signed one, gives another
/// `Authorization`.
fn assert_signed_as_sent(raw: &str, credentials: &Credentials, service: &str) {
    let (head, body) = raw.split_once("\r\n\r\n").unwrap();
    let fields: Vec<(String, &str)> = head
        .split("\r\n")
        .skip(1)
        .map(|line| line.split_once(':').unwrap())
        .map(|(name, value)| (name.to_ascii_lowercase(), value.trim()))
        .collect();
    let field = |name: &str| fields.iter().find(|(n, _)| n == name).map(|(_, value)| *value);
    assert_eq!(field("x-amz-security-token"), credentials.session_token.as_deref(), "{raw}");
    let extra: Vec<Header> = ["content-type", "x-amz-target"]
        .into_iter()
        .filter_map(|name| field(name).map(|value| Header::new(name, value)))
        .collect();
    let again = sigv4::sign(
        credentials,
        "POST",
        "/",
        "",
        &extra,
        body.as_bytes(),
        &sample_date(),
        "us-east-1",
        service,
        field("host").unwrap(),
    );
    assert_eq!(field("authorization"), Some(again.authorization.as_str()), "{raw}");
    assert_eq!(field("x-amz-date"), Some(again.amz_date.as_str()), "{raw}");
    assert_eq!(field("x-amz-content-sha256"), Some(again.content_sha256.as_str()), "{raw}");
}

#[test]
fn aws_requests_carry_every_header_that_is_signed() {
    let long_lived = Credentials::new("AKID-not-a-secret", "secret-not-a-secret");
    let temporary = long_lived.clone().with_session_token("sts-token-not-a-secret");
    for credentials in [long_lived, temporary] {
        for service in ["monitoring", "logs"] {
            let (addr, thread) = fake_server(ok_response());
            let aws = AwsClient::new(AwsConfig {
                endpoint: http_endpoint(addr),
                region: "us-east-1".to_string(),
                namespace: "Rattle/App".to_string(),
                credentials: credentials.clone(),
            });
            let sent = if service == "logs" {
                aws.put_log_events("/rattle/app", "stream-1", &[sample_log()], &sample_date())
            } else {
                aws.put_metric_data(&[sample_point()], &sample_date())
            };
            assert_eq!(sent, Ok(()));
            assert_signed_as_sent(&String::from_utf8(thread.join().unwrap()).unwrap(), &credentials, service);
        }
    }
}

#[test]
fn aws_format_emf_produces_valid_embedded_metric_schema() {
    let emf = format_emf("Rattle/App", &[sample_point()], 1_700_000_000_000).unwrap();
    let parsed = json::decode(&emf).unwrap();
    assert_has_keys(&parsed, &["_aws", "http_requests_total"], "aws emf");
    assert_eq!(parsed.get("http_requests_total").and_then(|v| v.as_f64()), Some(42.5));
    let aws = parsed.get("_aws").unwrap();
    assert_has_keys(aws, &["Timestamp", "CloudWatchMetrics"], "aws emf._aws");
    assert_eq!(aws.get("Timestamp").and_then(|v| v.as_f64()), Some(1_700_000_000_000.0));
    let json::Value::Array(cw) = aws.get("CloudWatchMetrics").unwrap() else {
        panic!("CloudWatchMetrics must be an array");
    };
    assert_eq!(cw.len(), 1);
    assert_has_keys(&cw[0], &["Namespace", "Dimensions", "Metrics"], "aws emf CloudWatchMetrics[0]");
    let json::Value::Array(metrics) = cw[0].get("Metrics").unwrap() else {
        panic!("Metrics must be an array");
    };
    assert_eq!(metrics.len(), 1);
    assert_has_keys(&metrics[0], &["Name", "Unit"], "aws emf Metrics[0]");
    assert_eq!(metrics[0].get("Name").and_then(|v| v.as_str()), Some("http_requests_total"));
    assert_eq!(metrics[0].get("Unit").and_then(|v| v.as_str()), Some("Count"));
}

#[test]
fn aws_emf_over_100_metrics_is_refused() {
    let make_points = |count: usize| -> Vec<MetricPoint> {
        (0..count)
            .map(|i| MetricPoint {
                name: format!("metric_{i}"),
                value: i as f64,
                unit: "Count".to_string(),
                timestamp: sample_time(),
            })
            .collect()
    };
    let ok_100 = make_points(MAX_EMF_METRICS);
    assert!(format_emf("Rattle/App", &ok_100, 1_700_000_000_000).is_ok());

    let over_100 = make_points(MAX_EMF_METRICS + 1);
    assert!(matches!(
        format_emf("Rattle/App", &over_100, 1_700_000_000_000),
        Err(Error::TooLarge(_))
    ));
}

#[test]
fn aws_invalid_cloudwatch_unit_is_refused() {
    let mut bad = sample_point();
    bad.unit = "Widgets".to_string();

    let aws = AwsClient::new(AwsConfig {
        endpoint: "http://127.0.0.1:1".to_string(),
        region: "us-east-1".to_string(),
        namespace: "Rattle/App".to_string(),
        credentials: Credentials::new("AKID-not-a-secret", "secret-not-a-secret"),
    });
    assert!(matches!(aws.put_metric_data(&[bad.clone()], &sample_date()), Err(Error::BadInput(_))));
    assert!(matches!(format_emf("Rattle/App", &[bad], 1_700_000_000_000), Err(Error::BadInput(_))));

    for unit in ["Seconds", "Bytes/Second", "Count/Second", "None", ""] {
        let mut p = sample_point();
        p.unit = unit.to_string();
        assert!(format_emf("Rattle/App", &[p], 1_700_000_000_000).is_ok(), "unit `{unit}` should be valid");
    }
}

// ---- Azure Monitor ----

#[test]
fn azure_ingest_logs_posts_dcr_stream_with_required_schema() {
    let (addr, thread) = fake_server(b"HTTP/1.1 204 No Content\r\nContent-Length: 0\r\n\r\n".to_vec());
    let cfg = AzureConfig::new(
        &http_endpoint(addr),
        "dcr-0123456789abcdef",
        "Custom-RattleLogs_CL",
        "azure-token-not-a-secret",
    );
    let client = AzureClient::new(cfg);
    client.ingest_logs(&[sample_log()]).unwrap();

    let raw = String::from_utf8(thread.join().unwrap()).unwrap();
    assert!(
        raw.starts_with(
            "POST /dataCollectionRules/dcr-0123456789abcdef/streams/Custom-RattleLogs_CL?api-version=2023-01-01 HTTP/1.1\r\n"
        ),
        "{raw}"
    );
    assert!(raw.contains("Authorization: Bearer azure-token-not-a-secret\r\n"), "{raw}");
    let (_, body) = raw.split_once("\r\n\r\n").unwrap();
    let parsed = json::decode(body).unwrap();
    let json::Value::Array(items) = parsed else {
        panic!("azure logs body must be an array");
    };
    assert_eq!(items.len(), 1);
    assert_has_keys(&items[0], &["TimeGenerated", "Severity", "Message"], "azure log item");
    assert_eq!(items[0].get("Message").and_then(|v| v.as_str()), Some("disk usage high"));
}

#[test]
fn azure_format_custom_metric_produces_required_schema() {
    let payload = format_custom_metric("Rattle/Metrics", &sample_point()).unwrap();
    let parsed = json::decode(&payload).unwrap();
    assert_has_keys(&parsed, &["time", "data"], "azure custom metric");
    let data = parsed.get("data").unwrap();
    assert_has_keys(data, &["baseData"], "azure data");
    let base = data.get("baseData").unwrap();
    assert_has_keys(base, &["metric", "namespace", "series"], "azure baseData");
    assert_eq!(base.get("metric").and_then(|v| v.as_str()), Some("http_requests_total"));
    assert_eq!(base.get("namespace").and_then(|v| v.as_str()), Some("Rattle/Metrics"));
    let json::Value::Array(series) = base.get("series").unwrap() else {
        panic!("series must be an array");
    };
    assert_eq!(series.len(), 1);
    assert_has_keys(&series[0], &["min", "max", "sum", "count"], "azure series[0]");
}

#[test]
fn azure_send_custom_metric_posts_resource_metrics_endpoint() {
    let (addr, thread) = fake_server(ok_response());
    let cfg = AzureConfig::new(
        &http_endpoint(addr),
        "dcr-unused",
        "Custom-Unused_CL",
        "azure-metrics-token-not-a-secret",
    );
    let client = AzureClient::new(cfg);
    client
        .send_custom_metric(
            "/subscriptions/sub-1/resourceGroups/rg-1/providers/Microsoft.Web/sites/app-1",
            "Rattle/Metrics",
            &sample_point(),
        )
        .unwrap();

    let raw = String::from_utf8(thread.join().unwrap()).unwrap();
    assert!(
        raw.starts_with(
            "POST /subscriptions/sub-1/resourceGroups/rg-1/providers/Microsoft.Web/sites/app-1/metrics HTTP/1.1\r\n"
        ),
        "{raw}"
    );
    assert!(raw.contains("Authorization: Bearer azure-metrics-token-not-a-secret\r\n"), "{raw}");
    let (_, body) = raw.split_once("\r\n\r\n").unwrap();
    let parsed = json::decode(body).unwrap();
    assert_has_keys(&parsed, &["time", "data"], "azure send_custom_metric body");
    let base = parsed.get("data").unwrap().get("baseData").unwrap();
    assert_has_keys(base, &["metric", "namespace", "series"], "azure send_custom_metric baseData");
}

// ---- Server error handling ----

#[test]
fn server_error_parses_json_code_and_message() {
    let body = r#"{"error":{"code":"PERMISSION_DENIED","message":"Caller lacks permission"}}"#;
    let resp = format!(
        "HTTP/1.1 403 Forbidden\r\nContent-Length: {}\r\n\r\n{}",
        body.len(),
        body
    );
    let (addr, _thread) = fake_server(resp.into_bytes());
    let cfg = GcpConfig::new(&http_endpoint(addr), "my-gcp-project", "gcp-token-not-a-secret");
    let err = GcpClient::new(cfg).write_time_series(&[sample_point()]).unwrap_err();
    match err {
        Error::Server(se) => {
            assert_eq!(se.status, 403);
            assert_eq!(se.code, "PERMISSION_DENIED");
            assert_eq!(se.message, "Caller lacks permission");
        }
        other => panic!("expected Server error, got {other:?}"),
    }
}

#[test]
fn a_refusal_has_the_name_that_the_service_gives_it() {
    // The first three are what the services answered to a request with no valid key, on 2026-12-30, the messages cut.
    let google = r#"{"error":{"code":401,"message":"No token.","status":"UNAUTHENTICATED","details":[]}}"#;
    let logs = r#"{"__type":"InvalidSignatureException","message":"Signature expired."}"#;
    let metrics = "<ErrorResponse xmlns=\"http://monitoring.amazonaws.com/doc/2010-08-01/\">\n  <Error>\n    <Type>Sender</Type>\n    \
                   <Code>SignatureDoesNotMatch</Code>\n    <Message>Not yet current.</Message>\n  </Error>\n</ErrorResponse>\n";
    for (status, body, code, message) in [
        (401, google, "UNAUTHENTICATED", "No token."),
        (400, logs, "InvalidSignatureException", "Signature expired."),
        (403, metrics, "SignatureDoesNotMatch", "Not yet current."),
        (403, r#"{"error":{"code":"AuthorizationFailed","message":"No."}}"#, "AuthorizationFailed", "No."),
        (403, r#"{"error":{"code":403,"message":"No."}}"#, "", "No."),
        (403, r#"{"status":403,"code":"Forbidden","message":"No."}"#, "Forbidden", "No."),
        (403, r#"{"__type":"N\u0430me"}"#, "Nme", ""),
        (400, r#"{"__type":"x.y#Not_Found.Here:http://internal.amazon.com/coral/x.y/#z"}"#, "Not_Found.Here", ""),
        (403, "<Code>Bad\n\u{1b}[1mName</Code>", "Bad1mName", ""),
        (400, "<Message>&lt;b&gt; &quot;R&amp;D&quot; isn&apos;t &#233;&#xE9; here</Message>", "", "<b> \"R&D\" isn't \u{e9}\u{e9} here"),
        (400, "<Message>&amp;lt; a & b; &no; &; &#; &#x110000; &#xD800; &lt</Message>", "", "&lt; a & b; &no; &; &#; &#x110000; &#xD800; &lt"),
        (502, "<html>", "", ""),
        (502, "<Code>cut", "", ""),
    ] {
        let response = client::Response { status, headers: Vec::new(), body: body.as_bytes().to_vec() };
        let Error::Server(refused) = parse_server_error(&response) else { panic!("{body}") };
        assert_eq!((refused.status, refused.code.as_str(), refused.message.as_str()), (status, code, message), "{body}");
    }
    let body = format!("<Code>{}</Code>", "x".repeat(1000)).into_bytes();
    let Error::Server(refused) = parse_server_error(&client::Response { status: 400, headers: Vec::new(), body }) else { panic!() };
    assert_eq!(refused.code, "x".repeat(64));
}

// ---- Validation & secret redaction ----

#[test]
fn invalid_names_and_values_are_refused_before_sending() {
    let gcp = GcpClient::new(GcpConfig::new("http://127.0.0.1:1", "bad/project", "tok-not-a-secret"));
    assert!(matches!(gcp.write_time_series(&[sample_point()]), Err(Error::BadInput(_))));

    let gcp_ok = GcpClient::new(GcpConfig::new("http://127.0.0.1:1", "ok-project", "tok-not-a-secret"));
    assert!(matches!(gcp_ok.write_time_series(&[]), Err(Error::BadInput(_))));

    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let point = MetricPoint { value, ..sample_point() };
        assert!(matches!(gcp_ok.write_time_series(&[point]), Err(Error::BadInput(_))), "{value}");
    }

    let mut bad_name = sample_point();
    bad_name.name = "a/../b".to_string();
    assert!(matches!(gcp_ok.write_time_series(&[bad_name]), Err(Error::BadInput(_))));

    let mut long_name = sample_point();
    long_name.name = "x".repeat(MAX_NAME + 1);
    assert!(matches!(gcp_ok.write_time_series(&[long_name]), Err(Error::TooLarge(_))));

    let big_batch = vec![sample_point(); MAX_BATCH + 1];
    assert!(matches!(gcp_ok.write_time_series(&big_batch), Err(Error::TooLarge(_))));

    let mut long_log = sample_log();
    long_log.message = "m".repeat(MAX_MESSAGE + 1);
    assert!(matches!(format_log_line(&long_log), Err(Error::TooLarge(_))));

    let aws = AwsClient::new(AwsConfig {
        endpoint: "http://127.0.0.1:1".to_string(),
        region: "us-east-1".to_string(),
        namespace: "Rattle/App".to_string(),
        credentials: Credentials::new("AKID-not-a-secret", "secret-not-a-secret"),
    });
    let bad_date = Date { year: 2026, month: 2, day: 30, hour: 0, minute: 0, second: 0 };
    assert!(matches!(aws.put_metric_data(&[sample_point()], &bad_date), Err(Error::BadDate(_))));
}

#[test]
fn a_log_batch_over_a_limit_is_refused_before_sending() {
    let endpoint = "http://127.0.0.1:1";
    let aws = AwsClient::new(AwsConfig {
        endpoint: endpoint.to_string(),
        region: "us-east-1".to_string(),
        namespace: "Rattle/App".to_string(),
        credentials: Credentials::new("AKID-not-a-secret", "secret-not-a-secret"),
    });
    let azure = AzureClient::new(AzureConfig::new(endpoint, "dcr-1", "Custom-Logs_CL", "tok-not-a-secret"));

    let too_many = vec![sample_log(); MAX_BATCH + 1];
    // Each message is within its own limit; together they are more than a body may be.
    let too_long = vec![LogEntry { message: "m".repeat(MAX_MESSAGE), ..sample_log() }; MAX_BODY / MAX_MESSAGE];
    for (batch, limit) in [(too_many, "log batch"), (too_long, "request body")] {
        let refused = Err(Error::TooLarge(limit));
        assert_eq!(aws.put_log_events("/rattle/app", "stream-1", &batch, &sample_date()), refused);
        assert_eq!(azure.ingest_logs(&batch), refused);
    }
}

#[test]
fn debug_output_redacts_all_secrets_and_tokens() {
    let gcp = GcpConfig::new("https://monitoring.googleapis.com", "proj", "gcp-secret-not-a-secret");
    let aws = AwsConfig {
        endpoint: "https://monitoring.us-east-1.amazonaws.com".to_string(),
        region: "us-east-1".to_string(),
        namespace: "Rattle".to_string(),
        credentials: Credentials::new("AKID-not-a-secret", "aws-secret-not-a-secret")
            .with_session_token("aws-token-not-a-secret"),
    };
    let azure = AzureConfig::new(
        "https://dce.eastus-1.ingest.monitor.azure.com",
        "dcr-1",
        "Custom-Logs",
        "azure-secret-not-a-secret",
    );

    for (dbg, secret) in [
        (format!("{gcp:?}"), "gcp-secret-not-a-secret"),
        (format!("{aws:?}"), "aws-secret-not-a-secret"),
        (format!("{aws:?}"), "aws-token-not-a-secret"),
        (format!("{azure:?}"), "azure-secret-not-a-secret"),
    ] {
        assert!(!dbg.contains(secret), "secret leaked in Debug: {dbg}");
        assert!(dbg.contains("[redacted]"), "missing [redacted] in Debug: {dbg}");
    }
}


#[test]
fn a_refusal_that_repeats_the_signed_request_does_not_print_the_token() {
    // AWS may answer a wrong signature with the request that should have been signed, and its headers.
    let body = r#"{"__type":"InvalidSignatureException","message":"The Canonical String for this request should have been 'POST\n/\n\nx-amz-security-token:aws-token-not-a-secret\n'"}"#;
    let answer = format!("HTTP/1.1 400 Bad Request\r\nContent-Length: {}\r\n\r\n{body}", body.len());
    let (address, _thread) = fake_server(answer.into_bytes());
    let client = AwsClient::new(AwsConfig {
        endpoint: http_endpoint(address),
        region: "us-east-1".to_string(),
        namespace: "Rattle".to_string(),
        credentials: Credentials::new("AKID-not-a-secret", "aws-secret-not-a-secret").with_session_token("aws-token-not-a-secret"),
    });
    let error = client.put_log_events("group", "stream", &[sample_log()], &sample_date()).unwrap_err();
    for text in [format!("{error:?}"), format!("{error:#?}"), error.to_string()] {
        assert!(text.contains("InvalidSignatureException"), "{text}");
        assert!(!text.contains("aws-token-not-a-secret"), "{text}");
    }
}

#[test]
fn aws_temporary_credentials_send_security_token_and_loopback_parses_ip() {
    assert!(build_endpoint_url("http://127.0.0.2:8080", "/x").is_ok());
    assert!(build_endpoint_url("http://[::1]:8080", "/x").is_ok());
    assert!(build_endpoint_url("http://192.168.1.1:8080", "/x").is_err());

    let resp = b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 27\r\nConnection: close\r\n\r\n{\"nextSequenceToken\":\"tok\"}".to_vec();
    let (addr, srv) = fake_server(resp);
    let creds = Credentials::new("not-a-secret-akid", "not-a-secret-key")
        .with_session_token("not-a-secret-sts-token");
    let aws = AwsClient::new(AwsConfig {
        endpoint: http_endpoint(addr),
        region: "us-east-1".into(),
        namespace: "Rattle/App".into(),
        credentials: creds,
    });
    aws.put_log_events("/rattle/app", "stream-1", &[sample_log()], &sample_date())
        .unwrap();
    let raw = srv.join().unwrap();
    let req = String::from_utf8_lossy(&raw);
    assert!(req.contains("X-Amz-Security-Token: not-a-secret-sts-token"), "{req}");
    assert!(req.contains("x-amz-security-token"), "{req}");
}
