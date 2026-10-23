---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ClientRequirementsHandlerTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ClientRequirementsHandlerTest.kt
lang: kt
loc: 252
kind: test
priority: 2
target: focus
subsystem: control.client-protocol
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
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ClientRequirementsHandler.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/Features.kt]]"

---
## Purpose

Spec for client feature requirements: hard/soft/off levels, invite gating, reject/warn IQs, and chat fallback.

## In the system

Drives `ClientRequirementsHandler.checkAndNotify` with feature-discovery states from member presence.

## Behavior notes

1. No config or `enabled=false`: always invite, nothing sent (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ClientRequirementsHandlerTest.kt:67-91).
2. A hard requirement rejects a client missing the feature with a `ClientRequirementsIq(REJECT)` listing feature name/level/details/url; clients without the requirements feature get a chat `Message` with the same text (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ClientRequirementsHandlerTest.kt:93-131).
3. Notification is once per member per session; `memberLeft` clears state (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ClientRequirementsHandlerTest.kt:132-145).
4. Members with undiscovered features, jibri, jigasi, and transcribers are exempt (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ClientRequirementsHandlerTest.kt:146-156).
5. `enforce=false` downgrades REJECT to WARN/SOFT; soft requirements warn but invite; `off` disables; unknown feature names are ignored (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ClientRequirementsHandlerTest.kt:160-240).
6. Multiple missing requirements go in one REJECT IQ, or one chat message per requirement for legacy clients (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ClientRequirementsHandlerTest.kt:207-230).

## Rust design

Port as `crates/focus` handler producing an enum `Decision { Invite, Reject(ClientRequirementsIq), Warn(...) }`. The client-requirements IQ lives in `crates/protocol` (docs/04 client-requirements namespace).

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. Vectors: HOCON requirement blocks (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ClientRequirementsHandlerTest.kt:244-252) and the REJECT/WARN IQ field sets.

## Open questions

none.
