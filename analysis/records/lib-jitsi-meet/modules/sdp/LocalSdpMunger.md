---
id: lib-jitsi-meet:modules/sdp/LocalSdpMunger.ts
repo: lib-jitsi-meet
path: modules/sdp/LocalSdpMunger.ts
lang: ts
loc: 163
kind: source
priority: 2
target: client
subsystem: client.sdp
status: done
decision: adapt
risk: medium
requirements: [R-cl-003]
touchpoints: ["http://jitsi.org/json-encoded-sources", "SourceInfo presence"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/sdp/SdpTransformUtil.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts]]"
  - "[[lib-jitsi-meet:modules/sdp/SDP.ts]]"
---
## Purpose

`LocalSdpMunger` rewrites the local SDP before it is signaled so the source-name identifiers line up with what the bridge and focus expect: it matches each media section's SSRC set against the known source map and stamps msids and identifiers (lib-jitsi-meet:modules/sdp/LocalSdpMunger.ts:16-41).

## In the system

Constructed per `TraceablePeerConnection` with the local endpoint id; applied to outgoing offers and answers.

## Behavior notes

1. `_transformMediaIdentifiers` sorts the media section's SSRC set and finds the source whose SSRC list matches exactly; the match supplies the source name (lib-jitsi-meet:modules/sdp/LocalSdpMunger.ts:41-70).
2. For sendonly and sendrecv audio and video m-lines the msid is rewritten from the matched source so the signaled track id is stable across renegotiations (lib-jitsi-meet:modules/sdp/LocalSdpMunger.ts:59-70, 147-154).
3. The munging is browser-conditional through the `browser` import, consistent with `usesSdpMungingForSimulcast` (lib-jitsi-meet:modules/browser/BrowserCapabilities.ts:321-323).

## Rust design

No port. Behavior reference for the `bridge` crate's source-name expectations in SDP from stock clients: msid and source attributes must survive munging with the values computed here. A Rust conformance client replicates the stamping.

## Performance opportunities

None applies. Runs once per local description (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream reference test: `LocalSdpMunger.spec.ts` (other agent's batch). No new fixtures required.

## Open questions

none
