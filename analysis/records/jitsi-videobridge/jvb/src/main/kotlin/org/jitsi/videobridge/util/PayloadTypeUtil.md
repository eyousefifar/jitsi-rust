---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/util/PayloadTypeUtil.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/util/PayloadTypeUtil.kt
lang: kt
loc: 125
kind: source
priority: 2
target: bridge
subsystem: control.colibri2
status: done
decision: port
risk: medium
requirements: [R-mx-009]
touchpoints: [RTP, "jingle:urn:xmpp:jingle:apps:rtp:1"]
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/format/PayloadType.kt]]"
---
## Purpose

Converts a Jingle `PayloadTypePacketExtension` into the typed `PayloadType` objects the
media layer uses. It lives in jvb to keep XML extension types out of jitsi-media-transform.

## In the system

`Colibri2ConferenceHandler` calls `PayloadTypeUtil.create` while applying
`conference-modify` media descriptions
(jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt:35).

## Behavior notes

1. Format parameters map by name; a nameless parameter (lib-jitsi-meet emits these for
   non-name=value SDP strings like RFC 2198) is dropped with a warning
   (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/util/PayloadTypeUtil.kt:68-80).
2. RTCP feedback types build a set of `"<type>"` or `"<type> <subtype>"` strings (lines 82-89).
3. The id truncates to a byte; the encoding name resolves via `createFrom` (lines 91-94).
4. The concrete class depends on encoding: VP8/VP9/AV1/H264/RTX take id+parameters (video
   also feedback); OPUS and telephone-event take clock rate and channels; RED and OTHER
   branch on media type, null otherwise (PayloadTypeUtil.kt:96-122).

## Rust design

Port as a function in the colibri2 handler module producing a `MediaPayloadType` enum,
with a `BTreeMap` for parameters. Keep facts 1-2 exactly; the feedback strings feed
allocation comparisons. Null becomes `None`.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Parse payload types once per media description, reuse across endpoints | Lighter join storms | low | Checklist 1: conversion allocates per parameter; caching removes repeats (docs/10 S6 spirit) |

## Tests and fixtures

No upstream test; `tests_to_port` empty. Decision `port` reason: the port gets a table test
over the fact-4 matrix, with colibri2 XML fixture fragments.

## Open questions

- Confirm the caller validates payload ids to 7 bits; the byte truncation of fact 3 could
  collide otherwise. Resolve in the Colibri2ConferenceHandler port.
