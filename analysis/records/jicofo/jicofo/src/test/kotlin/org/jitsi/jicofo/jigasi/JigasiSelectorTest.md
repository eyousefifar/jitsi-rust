---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/jigasi/JigasiSelectorTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/jigasi/JigasiSelectorTest.kt
lang: kt
loc: 143
kind: test
priority: 2
target: focus
subsystem: control.jigasi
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
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jigasi/JigasiDetector.kt]]"

---
## Purpose

Spec for jigasi instance selection: SIP vs transcriber capability, graceful shutdown, region preference, and participant-count load balancing.

## In the system

Drives a `JigasiDetector` subclass with colibri stats updates and checks `selectSipJigasi`/`selectTranscriber` choices.

## Behavior notes

1. Instances advertise `participants`, `region`, shutdown, and sip/transcriber support via colibri stats (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/jigasi/JigasiSelectorTest.kt:110-143).
2. Selection requires the right capability and skips instances in graceful shutdown (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/jigasi/JigasiSelectorTest.kt:37-53).
3. Preferred regions win, then local region, then lowest participant count; an explicit exclude list removes candidates (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/jigasi/JigasiSelectorTest.kt:55-105).

## Rust design

Port as the selection tiers in `crates/focus::jigasi`: capability filter -> shutdown filter -> preferred region -> local region -> min participants.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
