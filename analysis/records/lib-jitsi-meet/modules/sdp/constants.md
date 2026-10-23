---
id: lib-jitsi-meet:modules/sdp/constants.ts
repo: lib-jitsi-meet
path: modules/sdp/constants.ts
lang: ts
loc: 121
kind: source
priority: 2
target: client
subsystem: client.sdp
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: ["XEP-0320 DTLS-SRTP", "XEP-0176 ICE-UDP", "SourceInfo presence"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/sdp/SDP.ts]]"
  - "[[lib-jitsi-meet:modules/sdp/SDPDiffer.ts]]"
---
## Purpose

Type definitions for the SDP/jingle data model: ICE candidates and params, RTP maps, fmtp, rtcp-fb, extmaps, fingerprints, crypto, SSRC info, and the per-media source structures (lib-jitsi-meet:modules/sdp/constants.ts:3-121).

## In the system

Pure types. Consumed by `SDP`, `SDPDiffer`, and `SdpTransformUtil`.

## Behavior notes

1. `IMediaInfo` is the per-m-line model the diff and source matching run on: `mediaType`, `mediaindex`, `mid`, `ssrcGroups`, and the `ssrcs` map (lib-jitsi-meet:modules/sdp/constants.ts:96-106).
2. `IFingerprintData` carries an optional `required` flag and `setup` role, matching XEP-0320 fingerprint attributes (lib-jitsi-meet:modules/sdp/constants.ts:51-59).

## Rust design

No port. The `protocol` crate's SDP model should mirror these shapes so record cross-references stay simple.

## Performance opportunities

None applies. Type declarations only (docs/10-performance-playbook.md#5).

## Tests and fixtures

None. No new fixtures required.

## Open questions

none
