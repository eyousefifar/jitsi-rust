---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/util/OfferOptionsUtil.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/util/OfferOptionsUtil.kt
lang: kt
loc: 31
kind: source
priority: 2
target: focus
subsystem: control.jingle
status: done
decision: port
risk: low
requirements: [R-fc-004]
touchpoints: ["jingle contents (urn:xmpp:jingle:1)"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/"]
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/OfferOptions.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java]]"
---

## Purpose

One extension function, `OfferOptions.applyConstraints(participant)`, that ANDs every offer capability flag with the participant's advertised support (OfferOptionsUtil.kt:23-31).

## In the system

Called once per invited participant from `ParticipantInviteRunnable.createOffer` before `JingleOfferFactory.createOffer` (ParticipantInviteRunnable.java:289-299).

## Behavior notes

1. Seven flags are constrained: `audio`, `video`, `sctp`, `rtx`, `remb`, `tcc`, `opusRed`; each becomes `default && participant.hasXSupport()` (OfferOptionsUtil.kt:24-30).
2. The function mutates the receiver in place; there is no return value (OfferOptionsUtil.kt:23).
3. The capability probes come from `Participant` (hasAudioSupport etc.); their source is the participant's caps/features, per the Participant record.

## Rust design

`impl OfferOptions { fn apply_constraints(&mut self, p: &ParticipantCapabilities) }`. Keep the exact flag set and order; a missing probe must not silently enable a feature (parity with the AND).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Seven boolean ANDs per invite. |

## Tests and fixtures

No dedicated upstream test. Unit test each flag independently against a participant with/without support; covered further by the `jingle/` offer fixtures.

## Open questions

none
