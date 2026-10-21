---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/JitsiMeetConfig.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/conference/JitsiMeetConfig.kt
lang: kt
loc: 64
kind: source
priority: 1
target: focus
subsystem: control.conference
status: done
decision: port
risk: low
requirements: [R-fc-003]
touchpoints: ["<conference> (http://jitsi.org/protocol/focus)"]
rust_crates: [serde]
perf_items: 0
tests_to_port: []
fixtures_needed: ["focus-iq/"]
links:
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt]]"
---

## Purpose

Parses the per-conference properties carried in the client's `conference` IQ (`<property name value>` children, docs/04 section 3) into the three values the focus acts on: `rtcStatsEnabled`, `startAudioMuted`, `startVideoMuted` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/JitsiMeetConfig.kt:26-31).

## In the system

Constructed once per conference by `JitsiMeetConferenceImpl` from the property map `FocusManager` passed through the conference request (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:339; FocusManager.kt:90-117). Read by the invite logic for start-muted defaults and by the rtcstats flag on Colibri2 creates (Impl invite path, lines 984-1045; Colibri2Session create carries `rtcstatsEnabled`).

## Behavior notes

1. `rtcStatsEnabled` defaults to true when the property is absent or blank (JitsiMeetConfig.kt:29, 53-55).
2. `startAudioMuted`/`startVideoMuted` are optional integers; a blank value is null, and a non-integer value logs a warning and becomes null rather than failing the conference (lines 30-31, 33-40).
3. Property names are the constants `startAudioMuted`, `startVideoMuted`, `rtcstatsEnabled` (lines 58-64). These strings are client-visible (lib-jitsi-meet sends them).
4. `debugState` renders the three values as JSON with explicit nulls (lines 42-47).

## Rust design

A `JitsiMeetConfig` struct built from `HashMap<String, String>` with the same lenient parsing: `parse::<i64>()` failure logs and yields `None`; blank yields the default. Keep the property-name constants in one place shared with the conference-IQ parser in `crates/focus::xmpp`, so the wire strings stay exact.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Runs once per conference with three map lookups. |

## Tests and fixtures

No dedicated upstream test. The parsing rules are small; cover them with a unit test in the port plus a `focus-iq/` fixture: a `conference` IQ result/set carrying the three `<property>` elements, including a malformed integer.

## Open questions

none
