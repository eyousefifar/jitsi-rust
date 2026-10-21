---
id: jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/LocalParticipantKickedStatusCheck.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/selenium/status_checks/LocalParticipantKickedStatusCheck.kt
lang: kt
loc: 23
kind: source
priority: 1
target: recorder
subsystem: recorder.selenium
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/selenium/status_checks/LocalParticipantKickedStatusCheckTest.kt"]
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/CallStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/CallPage.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/AppCallPage.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/ExternalAPIPage.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachine.kt]]"
---

## Purpose

Detects that jibri's own participant was kicked from the conference and ends the session gracefully: returns `SeleniumEvent.LocalParticipantKicked`, which maps to `ComponentState.Finished` — a kick is not an error (jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/LocalParticipantKickedStatusCheck.kt:17-19; jibri:src/main/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachine.kt:61-63).

## In the system

Added to the check list only when `JibriSeleniumOptions.enableLocalParticipantStatusChecks` is on; default off, used by the SIP gateway (jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt:136, 238-240; jibri:src/main/kotlin/org/jitsi/jibri/service/impl/SipGatewayJibriService.kt:93). Requires the matching tracker script injected at join time (JibriSelenium.kt:288-292). The flag it reads is `window._isLocalParticipantKicked` on AppCallPage (AppCallPage.kt:350-365, set by the `xmpp.kicked` self-presence listener at 234-260) and `window.jibriPageState.localParticipantKicked` on ExternalAPIPage (ExternalAPIPage.kt:284-291).

## Behavior notes

1. Stateless and instantaneous: one probe, fire on true (:17-22). No timeout window — once kicked, end the session on the next poll round (up to 15 s later).
2. The probe's safe default is false (not kicked) on any script error (AppCallPage.kt:350-365; ExternalAPIPage.kt:284-291), so a broken page read never fabricates a kick.
3. Being kicked finishes rather than errors the session, so jibri reports a clean stop to the API (SeleniumStateMachine.kt:61-63).

## Rust design

Trivial struct implementing `CallStatusCheck`: `if call_page.is_local_participant_kicked().await { Some(SeleniumEvent::LocalParticipantKicked) } else { None }`. Port verbatim.

## Performance opportunities

None applies. One probe per 15 s round, and only in sip-gateway mode.

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/selenium/status_checks/LocalParticipantKickedStatusCheckTest.kt` (mock page): true -> event, false -> null. Pure logic; no fixtures.

## Open questions

none.
