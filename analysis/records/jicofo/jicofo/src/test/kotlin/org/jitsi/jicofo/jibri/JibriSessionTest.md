---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/JibriSessionTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/JibriSessionTest.kt
lang: kt
loc: 245
kind: test
priority: 2
target: focus
subsystem: control.jibri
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
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/jibri/JibriSession.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/JsonMessage.kt]]"

---
## Purpose

Spec for jibri session start: retry across instances, busy/invalid/busy-retry responses, and recording-params pass-through.

## In the system

Mocks the XMPP connection and detector to script `JibriIq` responses for `JibriSession.start()`.

## Behavior notes

1. A `service_unavailable` error from one jibri retries with another; with a single instance it gives up after maxNumRetries+1 attempts and throws `StartException` (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/JibriSessionTest.kt:92-126).
2. A BUSY/OFF response with `shouldRetry=true` retries with another jibri (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/JibriSessionTest.kt:128-153).
3. A `shouldRetry=false` ERROR response with a bad-request detail fails immediately as `NotRetryable`, the request advertises `supportsBadRequest`, and the detector is not told the instance failed (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/JibriSessionTest.kt:154-176).
4. Room recordingParams ride on the start IQ; absent parameters stay absent so Jibri keeps its defaults; no params means no extension (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/JibriSessionTest.kt:178-218).

## Rust design

Port the start state machine as an async fn in `crates/focus::jibri` returning `Result<JibriIq, StartError>` with `Retryable/NotRetryable` variants; `recordingParams` come from room metadata (optional per field).

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. Vectors: the scripted JibriIq responses above; the recording-params optionality matches the JSON metadata test in [[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/JsonMessageTest.kt]].

## Open questions

none.
