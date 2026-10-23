---
id: lib-jitsi-meet:modules/sdp/RtxModifier.spec.ts
repo: lib-jitsi-meet
path: modules/sdp/RtxModifier.spec.ts
lang: ts
loc: 363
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
tests_to_port: ["modules/sdp/RtxModifier.spec.ts"]
fixtures_needed: ["sdp/rtx/"]
links:
  - "[[lib-jitsi-meet:modules/sdp/RtxModifier.js]]"
  - "[[lib-jitsi-meet:modules/sdp/SDPUtil.ts]]"
---
## Purpose

Tests RTX SSRC allocation: adding rtx ssrcs and ssrc-groups for primary video ssrcs, cache reuse, and stripping.

## In the system

Karma unit test over full SDP strings (lib-jitsi-meet:modules/sdp/RtxModifier.spec.ts:77-362).

## Behavior notes

1. `modifyRtxSsrcs` adds one rtx ssrc line plus an FID group per primary video ssrc (lib-jitsi-meet:modules/sdp/RtxModifier.spec.ts:84-114).
2. The same primary ssrc reuses its cached rtx ssrc across calls; clearing the cache forces new values; a manually seeded cache is honored (lib-jitsi-meet:modules/sdp/RtxModifier.spec.ts:115-303).
3. Flexfec ssrcs receive no rtx; recvonly m-lines and m-lines with no video ssrcs are handled without error (lib-jitsi-meet:modules/sdp/RtxModifier.spec.ts:304-342).
4. `stripRtx` removes rtx ssrcs and FID groups and leaves non-rtx SDP untouched (lib-jitsi-meet:modules/sdp/RtxModifier.spec.ts:343-362).

## Rust design

Port as pure SDP transforms with an injectable ssrc cache. The wire-visible output (FID groups) must match byte-for-byte because the bridge parses them.

## Performance opportunities

None applies. Per SDP renegotiation only (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port the four groups with SDP fixtures under `analysis/fixtures/sdp/rtx/`.

## Open questions

none.
