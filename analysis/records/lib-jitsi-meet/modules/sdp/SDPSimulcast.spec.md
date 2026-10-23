---
id: lib-jitsi-meet:modules/sdp/SDPSimulcast.spec.ts
repo: lib-jitsi-meet
path: modules/sdp/SDPSimulcast.spec.ts
lang: ts
loc: 124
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
tests_to_port: ["modules/sdp/SDPSimulcast.spec.ts"]
fixtures_needed: ["sdp/simulcast/"]
links:
  - "[[lib-jitsi-meet:modules/sdp/SdpSimulcast.ts]]"
  - "[[lib-jitsi-meet:modules/sdp/SDP.ts]]"
---
## Purpose

Tests unified-plan simulcast munging: turning the local description into one with a SIM group and per-layer ssrcs.

## In the system

Karma unit test over full SDP strings (lib-jitsi-meet:modules/sdp/SDPSimulcast.spec.ts:35-124).

## Behavior notes

1. `mungeLocalDescription` rewrites a single-ssrc local SDP into the layer layout with one SIM group of the expected layer count (lib-jitsi-meet:modules/sdp/SDPSimulcast.spec.ts:44-59).
2. Subsequent setLocalDescription calls reuse the cached SSRCs, so the layers stay stable across renegotiations (lib-jitsi-meet:modules/sdp/SDPSimulcast.spec.ts:61-77).
3. Corner cases are no-ops: no ssrcs on the m-line, an existing SIM group with 3 ssrcs, and recv-only ssrcs (lib-jitsi-meet:modules/sdp/SDPSimulcast.spec.ts:79-124).

## Rust design

Port as a pure SDP transform with an ssrc cache. The SIM-group output is what the bridge's simulcast demux expects (doc 02).

## Performance opportunities

None applies. Per offer only (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port with SDP fixtures under `analysis/fixtures/sdp/simulcast/`.

## Open questions

none.
