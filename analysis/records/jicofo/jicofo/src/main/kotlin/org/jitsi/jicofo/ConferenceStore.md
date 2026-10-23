---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceStore.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceStore.kt
lang: kt
loc: 47
kind: source
priority: 2
target: focus
subsystem: control.conference
status: done
decision: port
risk: low
requirements: [R-fc-010]
touchpoints: []
rust_crates: [std, tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/FocusManager.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConference.java]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/util/ListConferenceStore.kt]]"
---
## Purpose

The read-side interface over the set of live conferences: lookup by room JID, list all, JVB-version pinning with expiry, and an ended-conference listener (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceStore.kt:24-47).

## In the system

`FocusManager` is the only implementation (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/FocusManager.kt:52). Consumers inject it as `conferenceStore`: the ktor REST pin endpoints (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ktor/Application.kt:305, 320), `LoadRedistributor`, `VisitorsManager`, `MuteIqHandler`, `AvModerationHandler`, `RoomMetadataHandler`, `JigasiIqHandler`, `JibriIqHandler`, and `AbstractAuthAuthority` (grep of `ConferenceStore`). `JitsiMeetConference.md` documents the conference side.

## Behavior notes

1. `getConference(jid)` returns the live conference or null; `getAllConferences` lists every one (ConferenceStore.kt:26-29).
2. Pinning: `pinConference(room, jvbVersion, duration)` and `unpinConference(room)` manage per-room bridge-version pins; `getPinnedConferences` exposes them (ConferenceStore.kt:31-33).
3. The `Listener` interface has a single callback, `conferenceEnded(name)` (ConferenceStore.kt:38-40).
4. `PinnedConference` is a flat DTO of strings for the REST view (ConferenceStore.kt:43-47).

## Rust design

Not a trait worth keeping: with one implementation the port collapses the interface into the focus actor's handle type (the registry query and pinning API on the conference-registry actor described in the FocusManager record). Listener registration becomes a `tokio::sync::mpsc` or `broadcast` subscription for `conferenceEnded(room)` events. The `PinnedConference` DTO stays for the REST surface.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | Interface only; behavior and costs live in the FocusManager implementation record (docs/10-performance-playbook.md#5). |

## Tests and fixtures

No upstream test (the implementation is tested via FocusManagerTest, listed there). decision: port with this written reason — acceptance comes from the FocusManager registry tests covering lookup, pinning, and ended-notification.

## Open questions

none
