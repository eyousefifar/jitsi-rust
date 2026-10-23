---
id: lib-jitsi-meet:modules/sdp/SDPUtil.spec.ts
repo: lib-jitsi-meet
path: modules/sdp/SDPUtil.spec.ts
lang: ts
loc: 205
kind: test
priority: 2
target: client
subsystem: client.sdp
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["modules/sdp/SDPUtil.spec.ts"]
fixtures_needed: ["sdp/"]
links:
  - "[[lib-jitsi-meet:modules/sdp/SDPUtil.ts]]"
---
## Purpose

Tests SDPUtil line helpers: ice ufrag parsing, codec preference/stripping for audio and video, high-profile handling, and ICE credential replacement.

## In the system

Karma unit test over m-line fragments and full SDP blobs (lib-jitsi-meet:modules/sdp/SDPUtil.spec.ts:4-205).

## Behavior notes

1. `parseICEUfrag` extracts the ufrag from a candidate line (lib-jitsi-meet:modules/sdp/SDPUtil.spec.ts:5-11).
2. `preferCodec` moves the preferred codec's payload types to the front of the m-line for audio and video (lib-jitsi-meet:modules/sdp/SDPUtil.spec.ts:12-40).
3. Codec stripping removes only the targeted codec's payload types; H264 high-profile stripping removes only the profile-id 42e01f variants and keeps VP9 when profile 0 is explicitly signaled (lib-jitsi-meet:modules/sdp/SDPUtil.spec.ts:42-111).
4. `replaceIceCredentialsAndStripCandidates` replaces every ufrag and pwd and removes candidate lines (lib-jitsi-meet:modules/sdp/SDPUtil.spec.ts:113-205).

## Rust design

Port as pure string/line functions in the client Rust core (or protocol crate if the focus needs them for offer surgery). The high-profile rule matters to codec negotiation conformance.

## Performance opportunities

None applies. Line processing per SDP, not per packet (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port with the embedded SDP fragments as fixtures under `analysis/fixtures/sdp/`.

## Open questions

none.
