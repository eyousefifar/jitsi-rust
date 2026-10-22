---
id: jibri:src/test/kotlin/org/jitsi/jibri/service/StartRequestValidatorTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/service/StartRequestValidatorTest.kt
lang: kt
loc: 108
kind: test
priority: 2
target: recorder
subsystem: recorder.service
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/StartRequestValidator.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/RecordingParams.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/RtmpUrlValidator.kt]]"
---

## Purpose

Pins `StartRequestValidator` end to end: minimal requests from any jicofo release pass for streaming, file recording, and SIP; bad RTMP URLs and bad recording params are refused.

## In the system

Acceptance check for [[jibri:src/main/kotlin/org/jitsi/jibri/service/StartRequestValidator.kt]]. The comment at jibri:src/test/kotlin/org/jitsi/jibri/service/StartRequestValidatorTest.kt:39-41 states the compat contract: a missing optional parameter must stay valid, or a new jibri refuses every request from older jicofo releases.

## Behavior notes

1. A request with only the parameters every jicofo release sends (`StreamingParams` with rtmp URL, bare `FileRecordingRequestParams`, bare `SipGatewayServiceParams`) validates without error (jibri:src/test/kotlin/org/jitsi/jibri/service/StartRequestValidatorTest.kt:42-67).
2. A stream whose RTMP URL fails validation (`.../live2/oooo`) raises `BadRequestException` (jibri:src/test/kotlin/org/jitsi/jibri/service/StartRequestValidatorTest.kt:69-82).
3. With tile layouts configured, recording params `("1280x720", "2")` validate; `("1280x720", "3")` (no canvas) raises `BadRequestException` (jibri:src/test/kotlin/org/jitsi/jibri/service/StartRequestValidatorTest.kt:84-107).

## Rust design

Port into `crates/recorder::service` tests. Keep the two RTMP vectors verbatim: `rtmp://a.rtmp.youtube.com/live2/abcd-1234-efgh-5678-ijkl` (valid) and `rtmp://a.rtmp.youtube.com/live2/oooo` (invalid). Validation returns `Result<(), BadRequest>`; the test asserts variants, not throw types.

## Performance opportunities

None applies. One validation pass per start request.

## Tests and fixtures

decision: port. This record is the test; port it into the `crates/recorder::service` test module together with the [[jibri:src/main/kotlin/org/jitsi/jibri/service/RecordingParams.kt]] resolver tests, since case 3 needs a configured `RecordingProfiles`.

## Open questions

none.
