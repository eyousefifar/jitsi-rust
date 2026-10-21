---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/Util.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/Util.java
lang: java
loc: 73
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: low
requirements: []  # docs 02-07 have no transcription requirement IDs
touchpoints: []
rust_crates: [reqwest, tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/action/ActionServicesHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/RemotePublisherTranscriptionHandler.java]]"
---

## Purpose

`Util` is a one-method static helper for the transcription package: `postJSON(address, json)` POSTs a JSON object to an HTTP endpoint and logs a non-200 outcome.

## In the system

`ActionServicesHandler` posts every action result and heartbeat through it (jigasi:src/main/java/org/jitsi/jigasi/transcription/action/ActionServicesHandler.java:224, 257). `RemotePublisherTranscriptionHandler` posts event and result webhooks through it (jigasi:.../transcription/RemotePublisherTranscriptionHandler.java:79, 107). Note this is a different class from `org.jitsi.jigasi.util.Util` (that one is linked from the `RemotePublisherTranscriptionHandler` record for other helpers).

## Behavior notes

1. Opens a fresh `HttpURLConnection` per call, sets `Content-Type: application/json; charset=UTF-8`, writes the JSON body as UTF-8, and never sets a connect or read timeout (jigasi:.../transcription/Util.java:45-57).
2. Non-200 responses are logged at error level and otherwise ignored; success consumes nothing (jigasi:.../transcription/Util.java:59-64).
3. `IOException` is caught, logged, and swallowed; callers cannot learn of failure (jigasi:.../transcription/Util.java:68-71).
4. The whole call runs synchronously on the caller's thread; `ActionServicesHandler` invokes it from its single-threaded pool, `RemotePublisherTranscriptionHandler` from its publishers (jigasi:.../action/ActionServicesHandler.java:214-226; RemotePublisherTranscriptionHandler.java:73-81).
5. `conn.disconnect()` always runs on the non-exception path, but on exception the connection leaks to the pool until GC (jigasi:.../transcription/Util.java:66-71).

## Rust design

Fold into a small `crates/sip/src/transcription/http.rs`: one shared `reqwest::Client` (per-record clients upstream allocate a new connection and TLS handshake per POST, fact 1), `async fn post_json(url: &str, body: &serde_json::Value)`. Add a connect/read timeout (10 s) and return `Result<(), reqwest::Error>`; callers log failures exactly as fact 2 does so behavior stays observable-identical.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Shared `reqwest::Client` with connection pooling | Removes one TCP+TLS handshake per POST; latency drops from ~RTT+handshake to ~RTT | low | Checklist item 4 (docs/10#5): upstream opens a new connection per call (fact 1); the action handler posts per result and per heartbeat, so handshakes multiply with speech rate |

Checklist (docs/10#5): 1. one JSON serialize per post, fine. 2. one UTF-8 copy of the body, unavoidable. 3. no locks. 4. one socket per post upstream, fixed by the table. 5. at 10x speech rate, socket churn is the first cost; pooling removes it. 6. no S1-S9 technique applies; plain client code.

## Tests and fixtures

No upstream test. Port-level test: non-200 and connection-refused paths log and do not propagate (facts 2-3); body bytes are UTF-8 JSON matching the input (fact 1).

## Open questions

none
