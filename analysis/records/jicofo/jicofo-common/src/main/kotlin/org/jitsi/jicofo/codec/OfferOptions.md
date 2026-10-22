---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/OfferOptions.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/OfferOptions.kt
lang: kt
loc: 31
kind: source
priority: 2
target: focus
subsystem: focus.jingle.codec
status: done
decision: port
risk: low
requirements: [R-fc-004]
touchpoints: ["Jingle (XEP-0166)"]
rust_crates: []
perf_items: 0
tests_to_port: ["jicofo/src/test/kotlin/org/jitsi/jicofo/codec/JingleOfferFactoryTest.kt"]
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/CodecUtil.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/CodecConfig.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/codec/JingleOfferFactory.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/util/OfferOptionsUtil.kt]]"
---

## Purpose

The per-offer flag set: which media, SCTP, transport-cc, REMB, RTX, and Opus-RED the focus includes for one participant or octo link (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/OfferOptions.kt:23-31).

## In the system

A plain mutable data class. `ParticipantInviteRunnable.createOffer` builds one per participant, applies participant constraints via `OfferOptionsUtilKt.applyConstraints` (jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java:289-300), and enables REMB only when TCC is off and the participant supports it (ParticipantInviteRunnable.java:295-298). `CodecUtil` consumes it gate by gate (see the CodecUtil record).

## Behavior notes

1. Defaults: `audio=true, video=true, sctp=true, tcc=true, remb=false, rtx=true, opusRed=true` (OfferOptions.kt:24-30). So a default offer has transport-cc and RTX and Opus RED, but no REMB.
2. Only `ParticipantInviteRunnable` mutates the flags after construction in the offer path (ParticipantInviteRunnable.java:289-298); `CodecUtil` reads them only.

## Rust design

`#[derive(Clone, Copy)] struct OfferOptions { audio: bool, video: bool, sctp: bool, tcc: bool, remb: bool, rtx: bool, opus_red: bool }` with `Default` matching fact 1. Copy semantics are safe: the flags are read-only inside offer building, and the ported `apply_constraints` (from [jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/util/OfferOptionsUtil.kt]) mutates a local copy.

## Performance opportunities

none applies. Seven booleans passed by value; no data path.

## Tests and fixtures

Port the `OfferOptions` matrix inside `jicofo/src/test/kotlin/org/jitsi/jicofo/codec/JingleOfferFactoryTest.kt` (worklist item `jicofo:.../codec/JingleOfferFactoryTest.kt`), which is also listed by the JingleOfferFactory record; this file has no dedicated test. The default vector of fact 1 must appear as a Rust `Default` test.

## Open questions

none.
