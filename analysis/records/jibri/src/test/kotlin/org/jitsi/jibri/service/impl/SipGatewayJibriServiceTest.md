---
id: jibri:src/test/kotlin/org/jitsi/jibri/service/impl/SipGatewayJibriServiceTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/service/impl/SipGatewayJibriServiceTest.kt
lang: kt
loc: 207
kind: test
priority: 2
target: recorder
subsystem: recorder.service.impl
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
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/SipGatewayJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/PjsuaClient.kt]]"
  - "[[jibri:src/test/kotlin/org/jitsi/jibri/helpers/SeleniumMockHelper.kt]]"
---

## Purpose

Lifecycle test for `SipGatewayJibriService`. It pins the start chain (join with unmute, pjsua start, SIP presence metadata) and stop behavior (always leave the call, always run `finalize_sip.sh`).

## In the system

Acceptance check for [[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/SipGatewayJibriService.kt]]. Selenium and `PjsuaClient` are mocks; `PjsuaClientMockHelper` replays `ComponentState` events like the file-recording helper (jibri:src/test/kotlin/org/jitsi/jibri/service/impl/SipGatewayJibriServiceTest.kt:66-78, 186-207).

## Behavior notes

1. Start joins the call with `unmute = true` and starts pjsua (jibri:src/test/kotlin/org/jitsi/jibri/service/impl/SipGatewayJibriServiceTest.kt:81-90).
2. Start pushes SIP metadata into presence as exactly `{"sip_address": "sip:sipAddress@sip.8x8.vc"}` (jibri:src/test/kotlin/org/jitsi/jibri/service/impl/SipGatewayJibriServiceTest.kt:91-97).
3. Success publishes exactly one `ComponentState.Running`; a pjsua failure (`RemoteSipClientBusy`) or join failure (`FailedToJoinCall`) publishes one `Error` (jibri:src/test/kotlin/org/jitsi/jibri/service/impl/SipGatewayJibriServiceTest.kt:98-129).
4. Stop always tells selenium to leave and runs `/opt/jitsi/jibri/finalize_sip.sh` regardless of the script's exit code (jibri:src/test/kotlin/org/jitsi/jibri/service/impl/SipGatewayJibriServiceTest.kt:131-182).

## Rust design

Port into `crates/recorder::service::sip` tests. Reuse the trait-fake pattern from the file-recording port: a fake selenium and a fake pjsua client that emit states. Keep the vectors: the presence metadata map and the finalize script path `/opt/jitsi/jibri/finalize_sip.sh`.

## Performance opportunities

None applies. Lifecycle test over mocked IO; no data path.

## Tests and fixtures

decision: port. This record is the test; port it into the `crates/recorder::service::sip` test module beside the pjsua output-parser tests. No fixtures beyond the constant vectors above.

## Open questions

none.
