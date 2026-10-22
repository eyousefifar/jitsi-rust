---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/Offer.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/Offer.kt
lang: kt
loc: 27
kind: source
priority: 2
target: focus
subsystem: control.jingle
status: done
decision: port
risk: low
requirements: [R-fc-004]
touchpoints: ["jingle contents (urn:xmpp:jingle:1)"]
rust_crates: [serde]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/"]
links:
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/codec/JingleOfferFactory.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMap.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/OfferOptions.kt]]"
---

## Purpose

Immutable value pair: a Jingle offer is a `ConferenceSourceMap` (the `source`/`ssrc-group` set) plus the raw jingle `content` extensions with payloads and transport (Offer.kt:27).

## In the system

Constructed in the invite path: `ParticipantInviteRunnable.createOffer` builds it from an empty source map plus `JingleOfferFactory.createOffer(offerOptions)` (ParticipantInviteRunnable.java:289-299), and `updateOffer` rebuilds it with real conference sources after Colibri allocation (ParticipantInviteRunnable.java:420, 486). The contents travel into the jingle `session-initiate` IQ.

## Behavior notes

1. Pure data class; equality covers both fields (Offer.kt:27).
2. The initial offer carries an empty source map and content extensions synthesized from `OfferOptions` (ParticipantInviteRunnable.java:292-299).
3. After allocation the offer is rebuilt as `Offer(conferenceSources, offer.getContents())`, reusing the same contents (ParticipantInviteRunnable.java:486).

## Rust design

`struct Offer { sources: ConferenceSourceMap, contents: Vec<Content> }` in `crates/focus` (or `crates/protocol` if `Content` lives there). Derive `Clone, PartialEq`. No behavior to port.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Constructed a few times per invite; no hot path. |

## Tests and fixtures

No dedicated upstream test. Coverage comes from the `jingle/` offer fixtures used by the `JingleOfferFactory` port; the data type needs no separate vectors.

## Open questions

none
