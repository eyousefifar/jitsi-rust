---
id: jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt
lang: kt
loc: 273
kind: source
priority: 1
target: recorder
subsystem: recorder.api
status: done
decision: port
risk: medium
requirements: [R-fc-009]
touchpoints: []
rust_crates: [axum, tokio, serde, serde_json, metrics]
perf_items: 1
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/api/http/HttpApiTest.kt"]
fixtures_needed: ["jibri/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt]]"
  - "[[jibri:src/main/java/org/jitsi/jibri/RecordingSinkType.java]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/Main.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/JibriStatusManager.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/health/JibriHealth.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/webhooks/v1/WebhookClient.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/metrics/JibriMetricsContainer.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/metrics/StatsConfig.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/error/BadRequest.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/error/JibriError.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/JibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/metrics/JibriMetrics.kt]]"
---
## Purpose

`HttpApi` serves jibri's external REST API under `/jibri/api/v1.0`: health query, start/stop service, and the optional Prometheus `/metrics` endpoint (jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt:90-151). It is the automation-facing API, mounted by `Main` alongside the internal API.

## In the system

`Main` constructs it with the manager, status manager, and webhook client, and mounts it on the external Jetty server (jibri:src/main/kotlin/org/jitsi/jibri/Main.kt:159-163). Start requests go straight to `JibriManager`; ongoing session updates flow to `WebhookClient`, not back over HTTP (jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt:108-110, 154-202).

## Behavior notes

1. `GET /jibri/api/v1.0/health` returns a `JibriHealth` built from the status manager's overall status plus the manager's current environment context (jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt:96-101).
2. `POST /jibri/api/v1.0/startService` maps exceptions to statuses: `JibriBusyException` -> 412, `BadRequestException` -> 400 with detail, `IllegalStateException` (missing required field) -> 412, anything else -> 500 (jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt:112-130). 200 means "accepted and tried", not "running" (jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt:108-110).
3. `POST /jibri/api/v1.0/stopService` calls `stopService` and returns 200 (jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt:135-139).
4. `GET /metrics` exists only when `StatsConfig.enablePrometheus` is set; it negotiates content type from the `Accept` header quality values (jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt:141-150).
5. Per-sink requirements: FILE needs `callLoginParams`, STREAM needs `youTubeStreamKey` and `callLoginParams`, GATEWAY needs `sipClientParams`; missing ones raise `IllegalStateException` (jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt:206-260).
6. The HTTP path always starts services with `usageTimeoutMinutes = 0`, i.e. no usage timeout (jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt:211, 233, 250).
7. A bare YouTube stream key is normalized to `$YOUTUBE_URL/$key` exactly like the XMPP path, so `RtmpUrlValidator` rejects malformed keys here too (jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt:228-231).
8. Session status updates (Running/Finished/Error) become webhook `JibriSessionStatus` events with the IQ status values ON/OFF and a failure reason on error (jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt:154-202).
9. Port and host come from `jibri.api.http.external-api-port`/`external-api-host` (the bare `http_api_port` CLI value is soft-deprecated) (jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt:264-272).

## Rust design

An `axum` router in `recorder::api::http` mounted by `Main` (docs/07 section 3 names axum for HTTP). `StartService` request struct with `#[serde(rename_all = "camelCase")]`; `sink_type` reuses the `RecordingSinkType` port. Error mapping is one `IntoResponse` impl over `StartError::{Busy, BadRequest, MissingField, Internal}` producing 412/400/412/500 to match fact 2. The service status handler is a closure forwarding `ComponentState` events to the webhook client task (fact 8); `JibriManager`'s async start already returns the errors the handler needs. `/metrics` uses the `metrics` crate's Prometheus exporter behind the same config flag (fact 4). Change that is safe: missing-field responses keep upstream's 412 status and message text; we do not switch them to 400 despite the semantic mismatch, because automation checks the status code.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Build the JSON deserializer once at server startup instead of per-request Jackson setup | Removes per-request mapper construction | low | Checklist item 1: per-message allocation on the start path; axum+serde does this by default |

Checklist (docs/10#5): request rate is one start per recording session; allocations, copies, locks, and syscalls are dominated by the service start itself, not the HTTP layer. At 10x (many jibri instances, not many requests per instance) nothing in this file breaks first. No packet-path technique applies.

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/api/http/HttpApiTest.kt` (jibri:src/test/kotlin/org/jitsi/jibri/api/http/HttpApiTest.kt:142-205 covers FILE/STREAM/GATEWAY starts). Add cases for the four status codes of fact 2. Fixture `jibri/`: one `startService` JSON body per sink type (shared with the JibriManager record) as the risk gate.

## Open questions

1. The `startService` route carries a TODO for `usageTimeout` support (jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt:60). Resolve by deciding whether our REST API adds it; wire-visible default stays 0 until then. blocked: deciding whether our rest api adds it; wire-visible default stays 0 until then — not answerable statically in this pass

## 