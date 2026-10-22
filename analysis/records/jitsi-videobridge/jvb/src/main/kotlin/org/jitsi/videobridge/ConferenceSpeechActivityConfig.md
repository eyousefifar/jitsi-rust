---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ConferenceSpeechActivityConfig.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/ConferenceSpeechActivityConfig.kt
lang: kt
loc: 39
kind: source
priority: 1
target: bridge
subsystem: control.conference
status: done
decision: port
risk: low
requirements: [R-mx-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/ConferenceSpeechActivity.java]]"
---

## Purpose

Config for conference speech activity: `videobridge.speech-activity.recent-speakers-count`, `.enable-silence-detection`, `.silence-detection-timeout` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ConferenceSpeechActivityConfig.kt:23-31). A singleton `config` instance backs them (lines 36-39).

## In the system

The only consumer is `ConferenceSpeechActivity`: the recent-speakers list is sized `recentSpeakersCount + 1`, `inSilence` initializes from `enableSilenceDetection`, and the silence timeout initializes from `silenceDetectionTimeout` (ConferenceSpeechActivity.java:92, 98, 125-127). Values are read at construction time, so config changes need a conference restart to apply (unverified whether anything re-reads them).

## Behavior notes

1. Three properties, read lazily from `JitsiConfig.newConfig` under the `videobridge.speech-activity` prefix, with metaconfig's caching-on-first-read semantics (ConferenceSpeechActivityConfig.kt:23-31).
2. Types: `Int`, `Boolean`, `Duration`. No defaults in the file; a missing key throws the metaconfig "not found" error at first access (ConferenceSpeechActivityConfig.kt:23-31, unverified for the exact failure surface).
3. Instance is a `@JvmField val config` companion singleton (ConferenceSpeechActivityConfig.kt:36-39).

## Rust design

Three fields of a `SpeechActivityConfig` struct in `crates/bridge::config`, parsed once at startup from the bridge config source (same keys, same types; R-mx-003). Keep the `recent_speakers_count + 1` sizing convention in the consumer, not here. No runtime mutation; no locks.

## Performance opportunities

None applies. Read-once config, no hot path (docs/10-performance-playbook.md#5 items 1-6).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

## Tests and fixtures

Covered indirectly by `jvb/src/test/kotlin/org/jitsi/videobridge/SpeechActivityTest.kt` config setup. Add a config-parse unit test in the port (missing key errors, default absence parity). No fixture.

## Open questions

none
