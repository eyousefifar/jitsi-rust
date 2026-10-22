---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ReinviteMethod.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/ReinviteMethod.kt
lang: kt
loc: 20
kind: source
priority: 2
target: focus
subsystem: control.conference
status: done
decision: port
risk: low
requirements: [R-fc-004]
touchpoints: ["jingle session-terminate (urn:xmpp:jingle:1)", "colibri2 ICE restart"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceConfig.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
---

## Purpose

Enum with two variants, `RestartJingle` and `ReplaceTransport` (ReinviteMethod.kt:20). It selects how the focus reacts when a bridge channel or conference must be re-established.

## In the system

Read from `ConferenceConfig.config.reinviteMethod` (ConferenceConfig.kt:120) and consumed in `JitsiMeetConferenceImpl` at the restart decision point (JitsiMeetConferenceImpl.java:2424): `RestartJingle` tears down and re-creates the participant jingle session, `ReplaceTransport` swaps the Colibri transport in place.

## Behavior notes

1. Two variants only; no methods (ReinviteMethod.kt:20).
2. Bound to config key `jicofo.conference.reinvite-method` (ConferenceConfig.kt:119-121); metaconfig parses the value by enum name.
3. `RestartJingle` compares true in the restart branch (JitsiMeetConferenceImpl.java:2424).

## Rust design

`enum ReinviteMethod { RestartJingle, ReplaceTransport }` with serde rename matching the config strings. Trivial.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Enum read once per restart event. |

## Tests and fixtures

No dedicated upstream test exists; that is the written reason for empty `tests_to_port`. The enum value is exercised through the ConferenceConfig and reinvite-path tests listed in the ConferenceConfig record.

No dedicated upstream test. Cover the config-string parsing in the ConferenceConfig unit tests.

## Open questions

none
