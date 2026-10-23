---
id: lib-jitsi-meet:modules/sdp/SdpTransformUtil.ts
repo: lib-jitsi-meet
path: modules/sdp/SdpTransformUtil.ts
lang: ts
loc: 404
kind: source
priority: 2
target: client
subsystem: client.sdp
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/sdp/SDP.ts]]"
  - "[[lib-jitsi-meet:modules/sdp/LocalSdpMunger.ts]]"
  - "[[lib-jitsi-meet:modules/sdp/SdpSimulcast.ts]]"
---
## Purpose

Typed wrappers around the `sdp-transform` library: `MLineWrap` for one media section and `SdpTransformWrap` for the parsed session, plus primary/secondary SSRC group parsers (lib-jitsi-meet:modules/sdp/SdpTransformUtil.ts:11-44, 368-404).

## In the system

The manipulation substrate for `LocalSdpMunger`, `SdpSimulcast`, `RtxModifier`, and `SDP`.

## Behavior notes

1. `parsePrimarySSRC` and `parseSecondarySSRC` read the first two SSRCs of an FID group, the primary and its RTX partner (lib-jitsi-meet:modules/sdp/SdpTransformUtil.ts:11-20).
2. `SdpTransformWrap.selectMedia(type)` returns wrapped m-lines of one media type; `toRawSDP` serializes back through `transform.write` (lib-jitsi-meet:modules/sdp/SdpTransformUtil.ts:382-404).
3. `MLineWrap` exposes the attribute accessors (`getSSRCAttrValue`, `getRtxSSRC`, `removeSSRC`, `addSSRCGroup`) that the mungers build on (lib-jitsi-meet:modules/sdp/RtxModifier.js usage at 36-79).

## Rust design

No port. Behavior reference. In Rust, the `protocol` crate replaces `sdp-transform` with its own SDP model; this file records which accessor semantics the munging logic expects (attribute lookup by ssrc id and name).

## Performance opportunities

None applies. Parsing once per description (docs/10-performance-playbook.md#5).

## Tests and fixtures

No dedicated upstream test; covered through the mungers' specs. No new fixtures required.

## Open questions

none
