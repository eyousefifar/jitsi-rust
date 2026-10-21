---
id: jibri:src/main/kotlin/org/jitsi/jibri/service/Errors.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/service/Errors.kt
lang: kt
loc: 26
kind: source
priority: 1
target: recorder
subsystem: recorder.service
status: done
decision: port
risk: low
requirements: []
touchpoints: ["jibri@http://jitsi.org/protocol/jibri"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/StreamingJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/SipGatewayJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentStates.kt]]"
---

## Purpose

Defines one shared session-scoped error value: `ErrorSettingPresenceFields` (jibri:.../service/Errors.kt:26).

## In the system

All three service implementations publish it as `ComponentState.Error` when the block which sets participant/presence fields after the call joins fails: file recording (jibri:.../service/impl/FileRecordingJibriService.kt:212-214), streaming (StreamingJibriService.kt:146), and the SIP gateway (SipGatewayJibriService.kt:168, 172). The manager's status handler stops the service on any `ComponentState.Error` and marks jibri unhealthy only for `ErrorScope.SYSTEM` (jibri:.../JibriManager.kt:267-274).

## Behavior notes

1. The error carries `ErrorScope.SESSION` and the message "Unable to set presence values" (Errors.kt:26).
2. SESSION scope means the failure affects only the current session; jibri as a whole stays healthy (jibri:.../status/ComponentStates.kt:36-46).
3. So a presence failure ends the recording but does not put the instance out of rotation. The failure reason surfaces in the jibri IQ status/failure reporting path (docs/04-protocol-reference.md, `<jibri>` element).

## Rust design

A const in the `crates/recorder` error module: an enum or static `JibriError { scope: ErrorScope::Session, detail: "Unable to set presence values" }`. The port keeps the exact scope and message string, because operators match on logs and the scope decides health handling. The three call sites reuse it.

## Performance opportunities

None applies. A constant value definition; no code path.

## Tests and fixtures

No upstream test exists for this file; `tests_to_port` is empty for that reason. The scope-driven health behavior is covered by the JibriManager record's tests, not here.

## Open questions

none.
