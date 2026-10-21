---
id: jibri:src/main/kotlin/org/jitsi/jibri/error/BadRequest.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/error/BadRequest.kt
lang: kt
loc: 37
kind: source
priority: 1
target: recorder
subsystem: recorder.error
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
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/error/JibriError.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/StartRequestValidator.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/RecordingParams.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt]]"
---

## Purpose

Two types for refusing an invalid start request: `BadRequest`, a session-scoped `JibriError` that never retries, and `BadRequestException`, thrown during request validation before any session exists (jibri:src/main/kotlin/org/jitsi/jibri/error/BadRequest.kt:26-37).

## In the system

Validation code throws `BadRequestException`: parameter checks in `RecordingParams` (jibri:src/main/kotlin/org/jitsi/jibri/service/RecordingParams.kt:104, 114, 117, 120) and `StartRequestValidator` (jibri:src/main/kotlin/org/jitsi/jibri/service/StartRequestValidator.kt:25). `JibriManager.validate` catches it, counts the `bad_requests` metric, and rethrows (jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt:142-149). The APIs turn it into wire responses: HTTP 400 with the detail (jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt:122-123), and XMPP failure IQ handling (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:361-365).

## Behavior notes

1. `BadRequest` fixes scope to SESSION and overrides `shouldRetry` to false (BadRequest.kt:26-28). Its doc comment states the contract: no Jibri instance can serve the request, so it must never be retried anywhere, and this instance stays healthy (BadRequest.kt:20-25).
2. `BadRequestException` carries only a `detail` string and is not a `JibriError` (BadRequest.kt:37).
3. The detail goes to the requester and its logs, so it must never contain a credential such as a stream key (BadRequest.kt:33-36). XmppApi redacts stream keys separately in logs (XmppApi.kt:524-525).
4. Wire shape on XMPP: a failure IQ with `status=OFF`, `failureReason=ERROR`, `shouldRetry=false`, plus a `BadRequestPacketExt` extension carrying the detail — but only when the requester advertised `supportsBadRequest` (XmppApi.kt:355-365).
5. Because the exception is thrown before session creation, refusing a request costs no instance (BadRequest.kt:30-32; metrics at JibriManager.kt:147).

## Rust design

One enum variant plus one validation error type.

- Add `BadRequest { detail: String }` to the `JibriError` enum ([jibri:src/main/kotlin/org/jitsi/jibri/error/JibriError.kt] record) with `scope() = Session`, `should_retry() = false`.
- Validation functions return `Result<T, BadRequestDetail>` where `BadRequestDetail` is a plain string wrapper; the start-request handler converts it to the enum variant. This mirrors the split between the exception (transport-free) and the error (transport-visible).
- Enforce the redaction rule (fact 3) in code review and with a test asserting stream keys never appear in `detail` values produced by param validation.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. Error construction happens once per refused request.

## Tests and fixtures

No upstream test targets this file; `RecordingParams` tests cover the throw sites. Port acceptance checks: a refused request produces the HTTP 400 body equal to `detail` and an XMPP failure IQ with `shouldRetry=false` and `BadRequestPacketExt` only for opt-in requesters (fact 4). Fixtures: one XMPP start IQ with and without the `supportsBadRequest` capability.

## Open questions

none
