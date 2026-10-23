---
id: lib-jitsi-meet:modules/sdp/SDP.spec.ts
repo: lib-jitsi-meet
path: modules/sdp/SDP.spec.ts
lang: ts
loc: 1783
kind: test
priority: 2
target: client
subsystem: client.sdp
status: done
decision: port
risk: low
requirements: [R-cl-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["modules/sdp/SDP.spec.ts"]
fixtures_needed: ["jingle/sdp-to-jingle/"]
links:
  - "[[lib-jitsi-meet:modules/sdp/SDP.ts]]"
  - "[[lib-jitsi-meet:modules/sdp/SDPUtil.ts]]"
---
## Purpose

The SDP-to-Jingle translation oracle: `toJingle`, `fromJingle`, `jingle2media`, cryptex support, and the remote-source update paths.

## In the system

Karma unit test (1783 lines) comparing full SDP strings against full Jingle XML for single and multiple m-lines, recv-only variants, and source-name attributes (lib-jitsi-meet:modules/sdp/SDP.spec.ts:19-1783).

## Behavior notes

1. `toJingle` maps each SDP m-line to a jingle content with description, payload-types, rtp-hdrext, ssrcs, ssrc-groups, and transport, with exact XML equality assertions (lib-jitsi-meet:modules/sdp/SDP.spec.ts:23-998).
2. `fromJingle` is the inverse mapping, and `jingle2media` produces the stripped media descriptions (lib-jitsi-meet:modules/sdp/SDP.spec.ts:999-1428).
3. Cryptex support: session-level and media-level `a=cryptex` lines map to and from Jingle (lib-jitsi-meet:modules/sdp/SDP.spec.ts:1429-1606).
4. `updateRemoteSources` handles source removal and media-level msid updates when a new remote description arrives (lib-jitsi-meet:modules/sdp/SDP.spec.ts:1656-1783).

## Rust design

This translation is a candidate for `crates/protocol` (SDP model + Jingle model + exact converters). The bridge and focus teams need the inverse direction for conformance fixtures even though clients do the translation in production.

## Performance opportunities

None applies to the test. Production translation runs per renegotiation, not per packet (docs/10-performance-playbook.md#5).

## Tests and fixtures

Extract the SDP/Jingle pairs into `analysis/fixtures/jingle/sdp-to-jingle/` and drive a Rust converter with them. This is the primary interop fixture source for the Jingle SDP bridge.

## Open questions

none.
