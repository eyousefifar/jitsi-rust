---
id: lib-jitsi-meet:modules/sdp/LocalSdpMunger.spec.ts
repo: lib-jitsi-meet
path: modules/sdp/LocalSdpMunger.spec.ts
lang: ts
loc: 166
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
tests_to_port: ["modules/sdp/LocalSdpMunger.spec.ts"]
fixtures_needed: ["sdp/"]
links:
  - "[[lib-jitsi-meet:modules/sdp/LocalSdpMunger.ts]]"
  - "[[lib-jitsi-meet:modules/sdp/SDP.ts]]"
---
## Purpose

Tests local SDP munging for unified plan: stripping label/mslabel ssrc attributes, adding msids with endpoint ids, and the source-name signaling msid transform.

## In the system

Karma unit test over full SDP strings with exact expected outputs (lib-jitsi-meet:modules/sdp/LocalSdpMunger.spec.ts:21-166).

## Behavior notes

1. `stripSsrcs` removes `label` and `mslabel` attributes from ssrc lines while keeping `cname` and `msid` (lib-jitsi-meet:modules/sdp/LocalSdpMunger.spec.ts:29-67).
2. `addMsids` appends the endpoint id to existing msid values and synthesizes a msid line when the m-line has none (lib-jitsi-meet:modules/sdp/LocalSdpMunger.spec.ts:68-128).
3. The source-name signaling transform rewrites msids to the `<endpointId>-<mediaType><idx>` source-name form used across the system (lib-jitsi-meet:modules/sdp/LocalSdpMunger.spec.ts:129-166).

## Rust design

The msid/source-name format is the same vocabulary the bridge and focus use to address sources (docs/04, ssma source names). Port the three transforms as pure SDP-line functions in the client Rust core; keep the exact SDP strings as fixtures.

## Performance opportunities

None applies. String munging per offer/answer, not per packet (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port the three transforms with their SDP fixtures to `analysis/fixtures/sdp/` and the client Rust core tests.

## Open questions

none.
