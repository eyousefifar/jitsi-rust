---
id: lib-jitsi-meet:modules/qualitycontrol/CodecSelection.spec.ts
repo: lib-jitsi-meet
path: modules/qualitycontrol/CodecSelection.spec.ts
lang: ts
loc: 503
kind: test
priority: 2
target: client
subsystem: client.quality
status: done
decision: port
risk: low
requirements: [R-cl-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["modules/qualitycontrol/CodecSelection.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/qualitycontrol/CodecSelection.ts]]"
  - "[[lib-jitsi-meet:modules/qualitycontrol/QualityController.ts]]"
  - "[[lib-jitsi-meet:service/RTC/CodecMimeType.ts]]"
---
## Purpose

Tests codec selection: how the client picks and switches the preferred video codec from participant codec lists, outbound-rtp CPU signals, P2P preference, and Firefox AV1 support.

## In the system

Karma unit test. It builds a real `JingleSessionPC` over mock connections plus a `QualityController` with mock participants that advertise codec lists (lib-jitsi-meet:modules/qualitycontrol/CodecSelection.spec.ts:23-51).

## Behavior notes

1. With a preference list in config, two joiners with `['vp9','vp8']` and `['vp8']` produce one debounced `setVideoCodecs(['vp9','vp8'], 'vp9')`; a join-then-leave burst triggers exactly one more call (lib-jitsi-meet:modules/qualitycontrol/CodecSelection.spec.ts:72-116, 397-414).
2. Old-logic (React Native) endpoints advertising a single codec force the list down to that codec (lib-jitsi-meet:modules/qualitycontrol/CodecSelection.spec.ts:95-115).
3. A CPU-limited encoder downgrades only while the current codec is not already the lowest complexity codec, and only for camera tracks (lib-jitsi-meet:modules/qualitycontrol/CodecSelection.spec.ts:188-378).
4. P2P sessions use the p2p preference order, not the jvb one (test asserts `['vp8','vp9']` for a p2p session versus `['vp9','vp8']` for jvb) (lib-jitsi-meet:modules/qualitycontrol/CodecSelection.spec.ts:451-458).
5. On Firefox 156 without AV1 decode, AV1 is removed from the jvb list; on other Firefox versions it is demoted to the end; the p2p list keeps AV1 (lib-jitsi-meet:modules/qualitycontrol/CodecSelection.spec.ts:461-502).

## Rust design

Pure decision logic. Port as `select_codecs(config_order, participants, cpu_limit, p2p, browser_caps) -> (list, preferred)` in the client Rust core with the debounce semantics preserved (one call per tick).

## Performance opportunities

None applies. Runs on join/leave and per stats window, not per packet (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port the join/leave debounce case, the CPU-downgrade table, the P2P order case, and the Firefox AV1 matrix to the client Rust core. No fixtures.

## Open questions

none.
