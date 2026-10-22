---
id: jibri:src/test/kotlin/org/jitsi/jibri/webhooks/v1/WebhookClientTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/webhooks/v1/WebhookClientTest.kt
lang: kt
loc: 164
kind: test
priority: 2
target: recorder
subsystem: recorder.webhooks
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [tokio, wiremock, serde_json]
perf_items: 0
tests_to_port: []
fixtures_needed: ["webhooks/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/webhooks/v1/WebhookClient.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/webhooks/v1/Events.kt]]"
---

## Purpose

Unit test for `WebhookClient` (jibri:src/main/kotlin/org/jitsi/jibri/webhooks/v1/WebhookClient.kt). It pins the autoscaler-facing contract: POST `/v1/status` with a `HealthEvent` JSON body to every subscriber, per update, tolerating errors and delays.

## In the system

The test swaps the Ktor engine for `MockEngine`, records every `HttpRequestData`, and routes by URL substring: `success` returns 200, `delay` waits 1 s then 200, `error` returns 400 (jibri:src/test/kotlin/org/jitsi/jibri/webhooks/v1/WebhookClientTest.kt:63-90). `TaskPools.ioPool` is replaced by an in-place executor for the spec and restored after (WebhookClientTest.kt:92-98). The status payloads are built inline as `JibriStatus(ComponentBusyStatus.IDLE, OverallHealth(HEALTHY|UNHEALTHY, mapOf()))` (WebhookClientTest.kt:49-62).

## Behavior notes

What the tests prove (each cites WebhookClientTest.kt):

1. One `updateStatus` with one subscriber sends exactly one request, `POST <base>/v1/status` (WebhookClientTest.kt:100-111).
2. The body is the Jackson serialization of `JibriEvent.HealthEvent("test", status)`, content type `application/json`, and contains `"jibriId":"test"` (WebhookClientTest.kt:112-121). This is the wire-format check the Events record points at.
3. A second `updateStatus` with a changed health sends a second body carrying the new status (WebhookClientTest.kt:122-132).
4. With three subscribers (`success`, `delay`, `error`), one update fans out three POSTs; the 400 from `error` and the 1 s delay do not prevent delivery, and all three requests exist (WebhookClientTest.kt:135-146).
5. A repeat update re-POSTs to all subscribers; the client keeps no dedup or backoff (WebhookClientTest.kt:147-158).

Vector extracts worth porting: URL paths `/v1/status` and `/v1/session/status`; the expected body `{"jibriId":"test","health":...}` as Jackson writes `JibriEvent.HealthEvent` (WebhookClientTest.kt:113-117); the three-URL routing table success/delay(WebhookClientTest.kt:1000ms)/error(WebhookClientTest.kt:400).

## Rust design

Port to `crates/recorder` against the reqwest-based client designed in [jibri:src/main/kotlin/org/jitsi/jibri/webhooks/v1/WebhookClient.kt]: replace MockEngine with a local `wiremock` server exposing the same three behaviors (200, delayed 200, 400). Assertions 1-5 unchanged; the body check compares against the `serde` serialization of the ported `HealthEvent`, which must byte-match Jackson's field order per the webhooks fixture.

## Performance opportunities

none applies. Test-only file; no data path.

## Tests and fixtures

`tests_to_port` is empty because this file is the test; decision: port means porting this file. Rust test target: `crates/recorder::webhooks::v1` integration tests with wiremock. Fixture `webhooks/` (golden HealthEvent/SessionEvent payloads from the Events record) must exist before the byte-equality body check passes.

## Open questions

none.
