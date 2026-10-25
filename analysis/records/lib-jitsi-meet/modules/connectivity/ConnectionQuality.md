---
id: lib-jitsi-meet:modules/connectivity/ConnectionQuality.ts
repo: lib-jitsi-meet
path: modules/connectivity/ConnectionQuality.ts
lang: ts
loc: 509
kind: source
priority: 2
target: client
subsystem: client.connectivity
status: done
decision: adapt
risk: medium
requirements: [R-cl-003]
touchpoints: ["colibri websocket JSON", "json-message@http://jitsi.org/jitmeet"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts]]"
  - "[[lib-jitsi-meet:modules/statistics/RTPStatsCollector.js]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
  - "[[lib-jitsi-meet:service/RTC/StandardVideoQualitySettings.ts]]"
---
## Purpose

`ConnectionQuality` computes the 0-100 percent connection-quality value per participant and broadcasts local stats to remote participants over the bridge data channel (lib-jitsi-meet:modules/connectivity/ConnectionQuality.ts:115-120, 20-22).

## In the system

Owned by `JitsiConference`. Input events come from `RTPStatsCollector` (`CONNECTION_STATS`), the bridge (`BRIDGE_BWE_STATS_RECEIVED`), and track lifecycle events; output goes out through `sendEndpointStatsMessage` and `ConnectionQualityEvents` (lib-jitsi-meet:modules/connectivity/ConnectionQuality.ts:184-263, 278-301).

## Behavior notes

1. The target bitrate model: `getTarget` sums per-layer kbps for all simulcast layers of the active resolution, then caps the result by a GCC-shaped ramp of `800 kbps * 1.08^(seconds since start)` (max 8 percent per second) after a 1 s grace (lib-jitsi-meet:modules/connectivity/ConnectionQuality.ts:29-79). `MAX_TARGET_BITRATE` is 2500 kbps (lib-jitsi-meet:modules/connectivity/ConnectionQuality.ts:26-29).
2. Local stats broadcast is a six-field subset (bitrate, connectionQuality, jvbRTT, maxEnabledResolution, packetLoss, serverRegion), sent as `type: 'stats'` over the data channel, skipped when `disableLocalStatsBroadcast` is set, and errors before the channel is ready are ignored (lib-jitsi-meet:modules/connectivity/ConnectionQuality.ts:277-301).
3. Connection interruptions force quality to 0 and broadcast immediately (lib-jitsi-meet:modules/connectivity/ConnectionQuality.ts:191-197).
4. Ramp-up clocks reset on video mute/unmute, codec change, and media-session activation switches; `_timeIceConnected` and `_timeVideoUnmuted` gate whether packet loss alone drives the score (lib-jitsi-meet:modules/connectivity/ConnectionQuality.ts:229-248, 332-360).
5. Bridge-count comes from the `bridge-count` presence property; download bandwidth comes from the bridge's BWE stats message divided to kbps (lib-jitsi-meet:modules/connectivity/ConnectionQuality.ts:252-263, 184-190).

## Rust design

No port. Client behavior reference. The `bridge` crate's `ReceiverStats`/BWE broadcast and the `focus` stats plumbing must produce what this client parses: the `stats` data-channel envelope and the `bridge-count`/`serverRegion` presence properties. The ramp model documents what stock clients display as quality.

## Performance opportunities

None applies. Statistics processing runs on the getStats poll interval (seconds), not per packet; the broadcast is one JSON message per poll (docs/10-performance-playbook.md#5 items 1-6).

## Tests and fixtures

Upstream has no dedicated unit test. Port the `getTarget`/`rampUp` formulas as Rust unit tests if a conformance client needs matching quality numbers. Fixture: one `type: 'stats'` data-channel capture. Not required for this record.

## Open questions

1. Exact quality formula coefficients in `_calculateConnectionQuality` beyond the packet-loss path (lib-jitsi-meet:modules/connectivity/ConnectionQuality.ts:306-410). Resolve in a second pass if a conformance client must reproduce the number. blocked: second pass over ConnectionQuality.ts:306-410 during the client workstream
