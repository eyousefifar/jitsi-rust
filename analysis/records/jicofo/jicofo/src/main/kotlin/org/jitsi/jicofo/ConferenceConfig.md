---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceConfig.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceConfig.kt
lang: kt
loc: 161
kind: source
priority: 2
target: focus
subsystem: focus.config
status: done
decision: port
risk: low
requirements: [R-fc-003, R-fc-007]
touchpoints: []
rust_crates: [config, serde]
perf_items: 0
tests_to_port: ["jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceConfigTest.kt"]
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/SourceSignaling.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceRoomFilter.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSet.kt]]"
---
## Purpose

All conference-behavior toggles in one config singleton: timeouts, owner election, sender and SSRC limits, source-signaling options, restart rate limits, and room-domain filtering (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceConfig.kt:29-160).

## In the system

Singleton `ConferenceConfig.config` (ConferenceConfig.kt:158-159). Consumers (grep of `ConferenceConfig.config`): `JitsiMeetConferenceImpl` (timeouts, auto-owner at 629, min participants at 1057, sender limits at 733/746/1018/1038, SSRC limits at 268-269), `Participant` (stripSimulcast 103, SSRC rewriting 185, mid demux 195, JSON sources 375, signaling delay 273, restart rate limits 117-130, ICE restart 498), `SourceSignaling` (stripSimulcast, SourceSignaling.kt:31), `ConferenceRoomFilter` (51-52), and `BaseJibri` (moderator checks, 178).

## Behavior notes

1. Keys read once at class init; several carry legacy mappings: `org.jitsi.focus.IDLE_TIMEOUT` → `jicofo.conference.initial-timeout`, `DISABLE_AUTO_OWNER` (inverted) → `jicofo.conference.enable-auto-owner`, `MAX_SSRC_PER_USER` → `jicofo.conference.max-ssrcs-per-user`, `SINGLE_PARTICIPANT_TIMEOUT` → `jicofo.conference.single-participant-timeout` (ConferenceConfig.kt:30-33, 35-38, 45-48, 54-57).
2. `getSourceSignalingDelayMs` does a floor lookup in a TreeMap keyed by conference size; sizes below the smallest key get 0 (ConferenceConfig.kt:88-93, 118).
3. `stripSimulcast` carries a wire contract: the bridge must rewrite to the first SSRC of the SIM group, because receivers are signaled only that SSRC and its RTX partner (ConferenceConfig.kt:124-140).
4. `enableIceRestart` gates in-place `session-info` ICE restarts; disabled means rejection with a full-restart fallback (ConferenceConfig.kt:107-113).
5. Room-domain filtering: an enable flag plus additional accepted domains parsed to JIDs (ConferenceConfig.kt:147-155).
6. Restart rate limits are three values consumed by `Participant`'s `RateLimitedStat`s (ConferenceConfig.kt:95-105).

## Rust design

One serde `ConferenceConfig` struct loaded once at startup with the `config` crate; legacy key aliases mapped in the loader so old deployment files keep working. The singleton disappears — the struct is passed through application state and into the conference actor at creation. `getSourceSignalingDelayMs` becomes a BTreeMap floor lookup, same semantics. The timeout fields feed the timers documented in the `JitsiMeetConferenceImpl` sidecar (`analysis/records/jicofo/jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl-notes.md`); their consumption is not re-derived here.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | Immutable startup data read per conference event; a plain struct field read has zero cost (docs/10-performance-playbook.md#5 item 3). |

## Tests and fixtures

Port `jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceConfigTest.kt`: legacy-key mapping, delay floor lookup, domain filter parsing. No fixtures.

## Open questions

1. Default values come from the packaged `reference.conf` via metaconfig, not this file; enumerate the defaults from `jicofo/src/main/resources/reference.conf` when the config loader is written so parity is exact. resolved: defaults are enumerated in jicofo/src/main/resources/reference.conf (packaged metaconfig defaults); the config loader reads the same keys for exact parity
