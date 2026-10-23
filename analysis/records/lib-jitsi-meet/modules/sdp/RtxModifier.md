---
id: lib-jitsi-meet:modules/sdp/RtxModifier.js
repo: lib-jitsi-meet
path: modules/sdp/RtxModifier.js
lang: js
loc: 208
kind: source
priority: 2
target: client
subsystem: client.sdp
status: done
decision: adapt
risk: medium
requirements: [R-cl-003]
touchpoints: ["urn:ietf:rfc:4588"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/sdp/SdpTransformUtil.ts]]"
  - "[[lib-jitsi-meet:modules/sdp/SdpSimulcast.ts]]"
  - "[[lib-jitsi-meet:modules/browser/BrowserCapabilities.ts]]"
---
## Purpose

`RtxModifier` generates and assigns RTX (RFC 4588) retransmission SSRCs for each primary video SSRC in the local SDP, keeping a stable primary-to-rtx mapping across renegotiations (lib-jitsi-meet:modules/sdp/RtxModifier.js:65-70, 14-16).

## In the system

Applied by `TraceablePeerConnection` when RTX is enabled and the browser supports it (`supportsRTX`, with Firefox below 96 excluded) (lib-jitsi-meet:modules/browser/BrowserCapabilities.ts:397-402).

## Behavior notes

1. For each primary video SSRC it reuses the primary's `cname` and `msid` attributes on the new RTX SSRC, so receiver-side source matching is unaffected (lib-jitsi-meet:modules/sdp/RtxModifier.js:28-79).
2. If an m-line already carries a different RTX SSRC for a primary, the old one and all its groups are removed before the new pair is added (lib-jitsi-meet:modules/sdp/RtxModifier.js:36-43).
3. The mapping is cached in `correspondingRtxSsrcs` and injectable through `setSsrcCache`, so the same pairing survives SDP regeneration (lib-jitsi-meet:modules/sdp/RtxModifier.js:14-16).
4. `stripSdp` removes every RTX ssrc and FID group, used when disabling RTX (lib-jitsi-meet:modules/sdp/RtxModifier.js:90-111).

## Rust design

No port. Behavior reference for the `bridge` crate: RTX FID groups from stock clients must be parsed and the SSRC pairs honored; the bridge's own RTX generation (when rewriting SSRCs) must use stable mappings the same way.

## Performance opportunities

None applies. Once per description (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream reference test: `RtxModifier.spec.ts` (other agent's batch). No new fixtures required.

## Open questions

none
