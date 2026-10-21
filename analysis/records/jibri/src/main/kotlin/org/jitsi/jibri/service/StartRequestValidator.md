---
id: jibri:src/main/kotlin/org/jitsi/jibri/service/StartRequestValidator.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/service/StartRequestValidator.kt
lang: kt
loc: 50
kind: source
priority: 1
target: recorder
subsystem: recorder.api
status: done
decision: port
risk: low
requirements: [R-fc-009]
touchpoints: ["jibri@http://jitsi.org/protocol/jibri"]
rust_crates: []
perf_items: 0
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/service/StartRequestValidatorTest.kt"]
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/error/BadRequest.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/RecordingParams.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/RtmpUrlValidator.kt]]"
---

## Purpose

Checks a start request before a session is created, and throws `BadRequestException` when the request can never succeed. This is where a check for a new request parameter belongs (jibri:.../service/StartRequestValidator.kt:24-26).

## In the system

`JibriManager` calls it inside its `validate` helper for all three start paths while the instance is still idle, converts a `BadRequestException` into a bad-request metric, and rethrows (jibri:.../JibriManager.kt:141-150, 177, 214, 236). Refusing while idle avoids going busy for a doomed request; in single-use mode a pointless busy state even causes a restart (JibriManager.kt:139-141).

## Behavior notes

1. Missing parameters are always valid: jicofo builds requests from a fixed field list, so an older release omits unknown fields, and refusing on absence would refuse every request from that release (StartRequestValidator.kt:26-30).
2. Streaming: validates the RTMP URL and resolves the recording profile (lines 36-40).
3. File recording: resolves the recording profile (lines 42-45).
4. SIP gateway: no parameter needs checking yet; a deliberate no-op (lines 47-49).
5. The profile resolution re-check happens again at service construction, but after validation it cannot fail (JibriManager.kt:182-184 comment).

## Rust design

A small struct in `crates/recorder` holding the RTMP validator and the `RecordingProfiles` port. Kotlin's three overloads become one method per request enum arm: `fn validate(&self, req: &StartRequest) -> Result<(), BadRequest>` where `StartRequest` is the enum of streaming/file/sip payloads. Keep the empty-parameter-is-valid rule (fact 1) by modeling every optional field as `Option`. Error messages stay identical to upstream so jicofo's surfaced failures do not change.

## Performance opportunities

None applies. Pure validation, once per start request, before any resource is touched (docs/10#5: no allocations, copies, locks, or syscalls of consequence).

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/service/StartRequestValidatorTest.kt`. It covers bad RTMP URLs, bad profile parameters, and the accept path. No fixtures needed.

## Open questions

none.
