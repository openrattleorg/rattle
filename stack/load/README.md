# load

Sends many requests to an HTTP/1.1 server and tells you how it did: requests a second, latency percentiles, how many answers had each status, and what failed, by kind. `load soak` does the same for a long time and fails if the server's memory or open files grow past a bound, or if requests start to fail. Plain `http://` only (no TLS yet), `std` only, and it reads answers with [`client`](../client/README.md). The name is the plain word for the job ([NAMING.yaml](../../NAMING.yaml)); `wrk`, `oha` and `k6` are other people's brands.

```sh
load http://127.0.0.1:8080/health -c 64 -d 10s                  # 64 kept connections, as fast as they are answered
load http://127.0.0.1:8080/health -c 64 -d 10s --new-connections # a new connection for each request
load http://127.0.0.1:8080/health -c 64 -d 10s -r 20000          # 20,000 requests a second, at fixed times
load http://127.0.0.1:8080/notes -X POST -H 'Content-Type: application/json' --body note.json -n 5000
load soak http://127.0.0.1:8080/health --pid 4242 -c 16 -r 2000 -d 8h --interval 1m --warmup 5m
```

`load --help` lists every option. A run lasts 10 s unless you give `-d` (a time) or `-n` (a number of requests); with both, whichever comes first ends it.

## Two ways to load a server

Without `-r`, each connection sends its next request when the last answer has come (a closed loop). A server that stalls then also stalls the load, and the requests that would have waited are never sent and never timed. Gil Tene calls this *coordinated omission* (his talk "How NOT to Measure Latency"; the README of [`wrk2`](https://github.com/giltene/wrk2) explains how it fixed `wrk`). It is fine for finding how fast a server can go; it hides how it feels when it is busy.

With `-r N`, request `i` is due at `i / N` seconds after the start, whatever the answers do, and its latency runs from then, not from when it was sent. A request that had to wait for a slow answer ahead of it on its connection is late by that wait, as a user would be. The report then has two sets of percentiles: *latency* from when each request was due, and *service time* from when it was sent. The difference between them is the queue. `tests.rt` has a server whose first answer takes 600 ms: the service time says all but one request were fast, the latency says a quarter of them waited 200 ms or more.

Latencies are kept in a histogram in the style of [HdrHistogram](https://hdrhistogram.org/) (Gil Tene): every value up to 2047 ns has its own count, and above that each doubling is cut into 1024 buckets, so a percentile is at most 0.1% over the true value, from nanoseconds to hours. Only answered requests have a latency. A request that failed is counted as a failure and is never also an answer.

## What it reports

| Line | Meaning |
|---|---|
| `requests` | Started, answered and failed, and the time from the start to the last answer |
| `rate` | Answers a second, connections opened, and requests sent again (see below) |
| `latency`, `p50` to `max` | As above. `p99.9` needs at least 1,000 answers to mean anything |
| `status codes` | The number of answers with each status. A 404 or a 503 is an answer, not a failure |
| `failures` | By kind: `connect refused`, `timeout` (connecting, sending and the whole answer share `--timeout`), `reset`, `closed without an answer`, `malformed answer`, `answer too large`, `other` |

A kept connection that the server closed in the meantime is not a failure for a request that may be repeated (GET, HEAD, PUT, DELETE, OPTIONS, TRACE: RFC 9110 section 9.2.2). It is sent again once on a new connection and shown under `retries`. A POST is never sent again: it counts as the failure it is.

## Soak

`load soak URL --pid PID -d TIME` runs the load, and every `--interval` looks at the server's process: `VmRSS` of `/proc/PID/status` (memory in RAM) and the entries of `/proc/PID/fd` (open files and sockets). The first look at or after `--warmup` is the baseline, so what a server takes while it starts is not growth. If no later look follows it, or the run ends before the warm-up, the tool uses the first sample of the run and says so. The run fails (exit status 1, with each reason printed) if:

- the most memory seen after the baseline passes it by more than `--max-memory-growth` (default 64M),
- the most open files seen passes it by more than `--max-open-files-growth` (default 16),
- more than `--max-failures` (default 0) requests failed after the baseline (no answer, or a status of 500 or more),
- no request was answered, or the server's numbers could not be read any more (has it exited?).

**Linux only.** On another system nothing is measured, the output says so, and only the failures are judged: reading the working set of a process on Windows needs a call into the system, which this crate does not make. The soak run is not part of `test.sh`; its tests run it for a second.

## Safe by default

A load test of someone else's server is an attack on it. The target must resolve only to this machine or a private network (loopback, 10/8, 172.16/12, 192.168/16, 169.254/16, `fc00::/7`, `fe80::/10`); anything else is refused unless you pass `--public`, which is for a server that is yours.

## Numbers

Linux build machine (Linux 7.0, container limited to 8 of its cores, the load and the server on the same 8), `rustc 1.99.0-nightly`, release build (`-C opt-level=3`), loopback, `GET`, 64 connections, 10 s each, one run each. [`notes`](../notes/README.md) is the example app, `hello` is the example of [`server`](../server/README.md) built as a program (`GET /hello/:name`).

```sh
STACK_OUT=out STACK_RUSTFLAGS="-C opt-level=3" stack/test.sh load notes   # also builds out/load and out/notes
out/notes 127.0.0.1:18080 &
out/load http://127.0.0.1:18080/health -c 64 -d 10s                       # kept connections
out/load http://127.0.0.1:18080/health -c 64 -d 10s --new-connections     # a new one for each request
```

| Server, path | Connections | Answers a second | p50 | p90 | p99 | p99.9 | max |
|---|---|---|---|---|---|---|---|
| `notes`, `/health` | kept | 469,623 | 14.8 us | 43.8 us | 313 us | 70.8 ms | 84.0 ms |
| `notes`, `/health` | new for each request | 40,772 | 1.48 ms | 1.96 ms | 3.61 ms | 6.16 ms | 9.83 ms |
| `hello`, `/hello/rattle` | kept | 469,929 | 15.2 us | 52.2 us | 394 us | 65.9 ms | 84.4 ms |
| `hello`, `/hello/rattle` | new for each request | 46,205 | 1.32 ms | 1.63 ms | 2.30 ms | 4.53 ms | 56.5 ms |

No request failed in any of them. With kept connections the server closes each connection after its 100th request (`MAX_REQUESTS`), so about 1 request in 100 includes a new connection (47,280 were opened for 4.7 million requests); the `p99.9` and `max` there are the slowest of those and of the scheduling of 128 busy threads on 8 cores, which this run does not tell apart.

At a fixed rate (`-r 20000`, same `notes` and path, 64 connections, 10 s), 200,000 requests were sent and answered, at 19,999.9 a second, with these percentiles:

| | p50 | p90 | p99 | p99.9 | max |
|---|---|---|---|---|---|
| latency (from when due) | 94.0 us | 138 us | 202 us | 281 us | 2.64 ms |
| service time (from sent) | 28.7 us | 62.0 us | 114 us | 194 us | 2.50 ms |

A soak run against `notes` (`load soak http://127.0.0.1:18080/health --pid $PID -c 16 -r 2000 -d 30s --interval 5s --warmup 5s`) answered 60,000 requests with none failing; memory stayed at 4.0 MiB at every look, and the open files went between 4 and 20 as connections came and went. It passed. That is a check that the tool works, not a long run: the point of a soak run is hours.

These are one run each on a machine that other jobs use. They show the size of the numbers, not a benchmark.

## Limits

One fixed request for the whole run; HTTP/1.1 (an HTTP/2 server is measured through its HTTP/1.1 side); a thread for each connection on both sides, so thousands of connections are thousands of threads; no TLS; the timer of a sleeping thread is as fine as the system's (about 1 ms on Linux, up to 16 ms on Windows), so at a high rate requests are sent in small bursts, never fewer than were due. The server of this stack serves at most 256 connections at once and answers the others with 503, so `-c` above that measures the 503s.

```sh
stack/test.sh load
python3 -B stack/controls.py load
```
