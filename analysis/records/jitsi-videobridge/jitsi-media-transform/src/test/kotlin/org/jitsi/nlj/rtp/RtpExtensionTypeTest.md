---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/RtpExtensionTypeTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/RtpExtensionTypeTest.kt
lang: kt
loc: 32
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-003]
touchpoints: [RTP, transport-cc]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RtpExtensions.kt]]"
---

## Purpose

Acceptance test for `RtpExtensionType.createFromUri`. Pins that a known extension URI round-trips to its enum value.

## In the system

Acceptance check for the `RtpExtensions` record, which owns the extension URI table used by header-extension encoding and parsing.

## Behavior notes

1. `createFromUri(RtpExtensionType.TRANSPORT_CC.uri)` returns exactly `RtpExtensionType.TRANSPORT_CC` — URI lookup is an exact string match into a map built from the enum's `uri` values (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/RtpExtensionTypeTest.kt:25-29; table at jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RtpExtensions.kt:121).

## Rust design

`decision: port`. Target `crates/bridge::rtp::extensions::tests` behind the `RtpExtensions` port. One test: `RtpExtensionType::from_uri(TransportCc.uri()) == Some(RtpExtensionType::TransportCc)`, plus a negative case for an unknown URI (`None`, matching the upstream `getOrDefault(uri, null)`).

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

Already listed in the `RtpExtensions` record's `tests_to_port`. Vector extract worth porting: the transport-cc URI literal `http://www.ietf.org/id/draft-holmer-rmcat-transport-wide-cc-extensions-01` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RtpExtensions.kt:77). No binary fixtures.

## Open questions

none
