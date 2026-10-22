---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/outgoing/MidStamperTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/outgoing/MidStamperTest.kt
lang: kt
loc: 92
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006, R-mx-007]
touchpoints: [RTP]
rust_crates: [bytes]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/MidStamper.kt]]"
---

## Purpose

Acceptance test for `MidStamper`: stamps the negotiated `MID` header extension on outgoing RTP for SSRCs that have a mapping, and nothing otherwise.

## In the system

Tests `MidStamper(streamInformationStore, midLookup)` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/MidStamper.kt]]). The mid lookup is injected as a lambda `ssrc -> mid?`, and extension negotiation is one `RtpExtension(midExtId=10, MID)` mapping.

## Behavior notes

1. Mids of assorted lengths are stamped and readable via `SdesHeaderExtension.getTextValue`: `"0"`, `"v3"`, `"audio-mid-7"`, and the 16-byte one-byte-extension maximum `"0123456789abcdef"`; odd lengths exercise the extension padding path (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/outgoing/MidStamperTest.kt:56-71).
2. An SSRC with no mapping is forwarded with no MID extension (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/outgoing/MidStamperTest.kt:73-79).
3. When MID is not negotiated at all, nothing is stamped even for a mapped SSRC (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/outgoing/MidStamperTest.kt:82-90).

## Rust design

Port as `crates/bridge::pipeline::mid_stamper::tests`. The lambda becomes `Arc<dyn Fn(u32) -> Option<&str> + Send + Sync>`. Assert with the Rust SDES read helper over the rewritten packet bytes.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::pipeline::mid_stamper::tests`. Vectors: the four mid strings (pin the 16-byte max and the odd-length padding) and the no-mapping/no-negotiation negatives. No fixtures.

## Open questions

none
