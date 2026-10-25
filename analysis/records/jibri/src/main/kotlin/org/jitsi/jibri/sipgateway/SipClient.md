---
id: jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/SipClient.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/sipgateway/SipClient.kt
lang: kt
loc: 109
kind: source
priority: 1
target: recorder
subsystem: sip.gateway
status: done
decision: port
risk: low
requirements: []
touchpoints: [SIP]
rust_crates: [tokio, tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/PjsuaClient.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/SipGatewayJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentStates.kt]]"
---
## Purpose

Defines the SIP client contract plus the request parameter type, and two string helpers that split a SIP address into scheme and address parts (jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/SipClient.kt:23-84, 86-109).

## In the system

`SipGatewayJibriService` reads `sipClientParams` and calls `getSipAddress`/`getSipScheme` for presence metadata (jibri:.../service/impl/SipGatewayJibriService.kt:164-165). `PjsuaClient` reads the same params to build its command line and calls the helpers at start (PjsuaClient.kt:105-106). `SipClient` has one implementation, `PjsuaClient`.

## Behavior notes

1. `SipClientParams` defaults: empty `sipAddress`, empty `displayName`, `autoAnswer = false`, `autoAnswerTimer = 30` s, null user/password/contact/proxy (jibri:.../SipClient.kt:23-67).
2. `toString` masks the password as `****` or "empty" (lines 68-71). The port must keep secrets out of logs the same way.
3. `getSipAddress` strips everything before the first colon when the string contains `sip:` or `sips:` (case-insensitive); otherwise the string is the address (lines 90-95, 108-109). The check is `contains`, not `startsWith`, so any embedded occurrence counts.
4. `getSipScheme` returns the part before that colon, defaulting to `sip` (lines 101-106).
5. `SipClient` is an abstract `StatusPublisher<ComponentState>` with `start` and `stop` (lines 74-84). No reconnect or state machine lives here.

## Rust design

`struct SipClientParams` (serde-deserializable from the request path) in `crates/sip/src/params.rs`; implement `Display` with the password redaction of fact 2 and add a debug_assert that `to_string` output contains no password. The two helpers become `fn split_sip_address(s: &str) -> (&str, &str)` returning `(scheme, address)` with the same `contains` semantics (facts 3-4), plus unit tests for `sip:`, `sips:`, uppercase, and no-scheme forms. `trait SipClient: start/stop` maps to an async trait whose only impl wraps the pjsua process.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Value types and two one-shot string splits per session; no data path |

## Tests and fixtures

No upstream unit test covers this file; `tests_to_port` is empty for that reason. The scheme-split cases above become the Rust unit tests, and the ported `SipGatewayJibriServiceTest` exercises the params end to end. No fixture needed.

## Open questions

1. `autoAnswerTimer` defaults to 30 even when `autoAnswer` is false (fact 1); the value is only used by pjsua in auto-answer mode. Confirm no other reader exists when porting the params struct. Currently unverified beyond these two files. blocked: not answerable from the corpus; needs port-time verification

## 