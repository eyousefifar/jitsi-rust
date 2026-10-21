---
id: jibri:src/main/kotlin/org/jitsi/jibri/service/JibriService.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/service/JibriService.kt
lang: kt
loc: 70
kind: source
priority: 1
target: recorder
subsystem: recorder.service
status: done
decision: port
risk: low
requirements: [R-fc-009]
touchpoints: ["jibri@http://jitsi.org/protocol/jibri"]
rust_crates: [serde, serde_json]
perf_items: 0
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/service/AppDataTest.kt"]
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/JibriServiceStateMachine.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/StatusPublisher.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/StatefulJibriService.kt]]"

---

## Purpose

Base types of the service layer: the `AppData` JSON payload parsed from the jibri IQ, `ServiceParams`, the `JibriServiceStatusHandler` type, and the abstract `JibriService` which every feature service extends (jibri:.../service/JibriService.kt:30-70).

## In the system

`JibriManager` is the only starter of services. It takes a `ServiceParams`, adds a `JibriServiceStatusHandler` to each service, and calls `start()` on the io pool and `stop()` synchronously (jibri:.../JibriManager.kt:254-305, 310-341). The three implementations (`FileRecordingJibriService`, `StreamingJibriService`, `SipGatewayJibriService`) extend it through `StatefulJibriService`, which attaches the `JibriServiceStateMachine`. `XmppApi` parses `AppData` out of the IQ's app-data JSON (jibri:.../api/xmpp/XmppApi.kt:427) and builds `ServiceParams` from the environment's usage timeout (XmppApi.kt:429). `HttpApi` passes `usageTimeoutMinutes = 0` (jibri:.../api/http/HttpApi.kt:211, 233, 250).

## Behavior notes

1. `AppData` ignores unknown JSON fields and carries one map under `file_recording_metadata`, written later to the recording's metadata file (JibriService.kt:35-43; consumed in FileRecordingJibriService.kt:73, 252-256).
2. `ServiceParams` is `usageTimeoutMinutes` plus `AppData` (lines 48-51). The manager treats `0` as "no usage timeout" and otherwise schedules a stop (JibriManager.kt:290-301).
3. `JibriServiceStatusHandler` is `(ComponentState) -> Unit` (line 53). Handlers run synchronously on the publishing thread, in registration order (jibri:.../util/StatusPublisher.kt:36-55).
4. `JibriService` extends `StatusPublisher<ComponentState>` and declares abstract `start()` and `stop()` (lines 60-70).
5. `JibriServiceStatus` (FINISHED/ERROR, lines 25-28) has no references anywhere else in `src/` (grep). Dead code; the port drops it.

## Rust design

`trait JibriService` in `crates/recorder`: `async fn start(&mut self)` and `async fn stop(&mut self)`, plus a status feed implemented by the `StatusPublisher` port (a `tokio::sync::mpsc` of `ComponentState` events, so handlers stop blocking the publishing thread). `AppData` is a `#[derive(Deserialize)]` struct with `#[serde(rename = "file_recording_metadata", deny_unknown_fields = false)]` and a `serde_json::Map` payload; upstream's map is schemaless, so the port stays schemaless. `ServiceParams` is a plain struct. The dead enum from fact 5 is dropped; that changes nothing observable.

## Performance opportunities

None applies. Type and data-class definitions on the control plane; one JSON parse per start request (docs/10#5: per-message, not per-packet, and start requests are rare).

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/service/AppDataTest.kt`; it covers the `file_recording_metadata` JSON shape and unknown-field tolerance. A captured jibri IQ with an app-data payload is a useful later fixture but not required here.

## Open questions

none.
