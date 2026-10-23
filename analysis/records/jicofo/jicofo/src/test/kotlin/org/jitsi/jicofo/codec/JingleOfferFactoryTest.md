---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/codec/JingleOfferFactoryTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/codec/JingleOfferFactoryTest.kt
lang: kt
loc: 62
kind: test
priority: 2
target: focus
subsystem: focus.jingle.codec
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
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/codec/JingleOfferFactory.java]]"

---
## Purpose

Spec for the Jingle offer builder: which contents and RTX payloads appear by default and under options.

## In the system

Acceptance check for [[jicofo:jicofo/src/main/java/org/jitsi/jicofo/codec/JingleOfferFactory.java]].

## Behavior notes

1. Default offer has audio, video, and data contents, and RTX payloads in video (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/codec/JingleOfferFactoryTest.kt:32-41).
2. Options drop audio/sctp contents (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/codec/JingleOfferFactoryTest.kt:42-48).
3. `rtx = false` removes RTX payloads from video (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/codec/JingleOfferFactoryTest.kt:49-55).

## Rust design

Port `JingleOfferFactory` as a builder over `crates/protocol` jingle content/payload models with an `OfferOptions { audio, sctp, rtx }` struct.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. Vectors: content names audio/video/data and the rtx payload presence checks (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/codec/JingleOfferFactoryTest.kt:35-54).

## Open questions

none.
