---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/visitors/VisitorsConfig.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/visitors/VisitorsConfig.kt
lang: kt
loc: 55
kind: source
priority: 2
target: focus
subsystem: control.visitors
status: done
decision: port
risk: low
requirements: [R-fc-003]
touchpoints: ["visitors IQ (http://jitsi.org/protocol/visitors)"]
rust_crates: [config]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorsManager.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ConferenceUtil.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/util/RateLimitedStat.kt]]"
---

## Purpose

Config for the visitors feature: `enabled`, `maxParticipants`, `maxVisitorsPerNode`, `notificationInterval`, `autoEnableBroadcast`, `requireMucConfigFlag`, `enableLiveRoom` (VisitorsConfig.kt:24-49).

## In the system

Singleton `VisitorsConfig.config`, read by `ConferenceIqHandler` (visitor routing decisions), `VisitorsManager`, `ConferenceUtil`, and `JitsiMeetConferenceImpl` (the visitor-count stat uses `notificationInterval`, JitsiMeetConferenceImpl.java:158).

## Behavior notes

1. All seven keys live under `jicofo.visitors.*` with no legacy fallback (VisitorsConfig.kt:25-49).
2. `notificationInterval` is a `Duration`; it throttles visitor-count updates through `RateLimitedStat` (VisitorsConfig.kt:35-37; JitsiMeetConferenceImpl.java:158).
3. `maxParticipants` and `maxVisitorsPerNode` gate when a conference becomes a visitors candidate and how many visitors a shard takes (consumers in ConferenceIqHandler/VisitorsManager records; unverified here).
4. Defaults come from reference.conf, not this file.

## Rust design

Fields on the `focus` config struct. Keep the key names; the docker `jitsi-meet.cfg.lua` / visitors deployment sets them (docker-jitsi-meet visitors.cfg record).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Read-once config. |

## Tests and fixtures

No dedicated upstream test exists; that is the written reason for empty `tests_to_port`. Consumers (VisitorsManager/IQ handler records) cover the logic these keys configure.

No upstream test. Config parsing covered by the shared focus config tests.

## Open questions

- The exact decision logic for `autoEnableBroadcast` and `requireMucConfigFlag` belongs to the VisitorsManager/ConferenceIqHandler records (unverified here).
