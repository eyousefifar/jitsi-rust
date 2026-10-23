---
id: lib-jitsi-meet:modules/sdp/SdpSimulcast.ts
repo: lib-jitsi-meet
path: modules/sdp/SdpSimulcast.ts
lang: ts
loc: 228
kind: source
priority: 2
target: client
subsystem: client.sdp
status: done
decision: adapt
risk: medium
requirements: [R-cl-003]
touchpoints: ["SourceInfo presence"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/sdp/SdpTransformUtil.ts]]"
  - "[[lib-jitsi-meet:modules/browser/BrowserCapabilities.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts]]"
---
## Purpose

`SdpSimulcast` turns a single-stream video m-line into a three-layer (or configured layer count) SIM-group simulcast m-line, and rewrites incoming simulcast m-lines down to the primary layer for browsers that munge SDP (lib-jitsi-meet:modules/sdp/SdpSimulcast.ts:14-28).

## In the system

Used by `TraceablePeerConnection` on Chromium, React Native, and WebKit — the browsers for which `usesSdpMungingForSimulcast()` is true (lib-jitsi-meet:modules/browser/BrowserCapabilities.ts:321-323).

## Behavior notes

1. Layer count comes from the `SIM_LAYERS` constant list; extra SSRCs are generated with `Math.floor(Math.random() * 0xffffffff)` and share the primary's `cname` and `msid` attributes (lib-jitsi-meet:modules/sdp/SdpSimulcast.ts:96-120).
2. The generated sources are advertised with an `a=ssrc-group:SIM primary s2 s3` line (lib-jitsi-meet:modules/sdp/SdpSimulcast.ts:114-118).
3. An SSRC cache keyed by mid preserves the generated SSRCs across renegotiations so the bridge sees stable source identities (lib-jitsi-meet:modules/sdp/SdpSimulcast.ts:24-51).
4. In the receive direction the munging strips the extra layers so the browser sees one stream per source; the bridge forwards the layers it chooses (lib-jitsi-meet:modules/sdp/SdpSimulcast.ts:18-28 context).

## Rust design

No port. Behavior reference for the `bridge` crate: for munging clients the SIM group in the SDP is the simulcast advertisement, and stable SSRCs across renegotiations are required because the bridge keys sources on them. A Rust test client that negotiates VP8 simulcast must produce the same shape.

## Performance opportunities

None applies. Munging runs once per description (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream reference test: `SDPSimulcast.spec.ts` and `TPCUtils.spec.ts` simulcast branches (other agent's batch). No new fixtures required.

## Open questions

none
