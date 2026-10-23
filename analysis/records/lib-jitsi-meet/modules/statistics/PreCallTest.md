---
id: lib-jitsi-meet:modules/statistics/PreCallTest.ts
repo: lib-jitsi-meet
path: modules/statistics/PreCallTest.ts
lang: ts
loc: 40
kind: test
priority: 2
target: client
subsystem: client.stats
status: done
decision: adapt
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
---
## Purpose

Thin wrapper around the npm package `@jitsi/precall-test` 1.0.6 (lib-jitsi-meet:package.json:21). It defines the result and ICE-server interfaces and exports `runPreCallTest`, one async entry that measures network conditions before a call.

## In the system

`JitsiMeetJS` imports it and exposes `runPreCallTest(iceServers)` on the public API object (lib-jitsi-meet:JitsiMeetJS.ts:32,606-607). The measurement logic itself lives in the npm package, not here. Despite its location, it does not touch the in-call collectors (RTPStatsCollector, LocalStatsCollector); it runs once before a call. The jitsi-meet app drives it from the pre-meeting screen: it fetches ephemeral TURN credentials, calls the API, and stores the result in redux (jitsi-meet:react/features/base/premeeting/actions.web.ts:30-52, ConnectionStatus.tsx:152).

## Behavior notes

1. `runPreCallTest` constructs `PreCallTest` from `@jitsi/precall-test` and awaits `start(iceServers)`; the result resolves through a Promise (lib-jitsi-meet:modules/statistics/PreCallTest.ts:36-40).
2. The test path is client-to-client over a TURN relay: two PeerConnections meet at the relay, then send test traffic through a data channel to measure conditions (lib-jitsi-meet:modules/statistics/PreCallTest.ts:27-34).
3. `IPreCallResult` carries five metrics: `fractionalLoss`, `jitter`, `mediaConnectivity`, `rtt`, `throughput` (lib-jitsi-meet:modules/statistics/PreCallTest.ts:4-18).
4. Upstream doc defect: the field comments are rotated one position. The comment above `fractionalLoss` describes bandwidth, the one above `jitter` describes RTT, the one above `mediaConnectivity` describes jitter, the one above `rtt` describes loss, and the inline comment on `throughput` describes connectivity (lib-jitsi-meet:modules/statistics/PreCallTest.ts:5-17). Trust the names, not the comments.
5. Type mismatch: the function declares `Promise<IPreCallResult | string>` (lib-jitsi-meet:modules/statistics/PreCallTest.ts:36), its JSDoc says `Promise<IPreCallResult | any>` (lib-jitsi-meet:modules/statistics/PreCallTest.ts:34), and `JitsiMeetJS.runPreCallTest` types it `Promise<IPreCallResult | any>` (lib-jitsi-meet:JitsiMeetJS.ts:606).

## Rust design

Adapt, not port. Clients are not port targets (ANCHOR), and no server component sees this traffic beyond the stock TURN relay. Keep it as a behavior reference for the Nitro client workstream: if our own apps want a pre-call check, implement the probe natively (two peer connections through a TURN relay, data-channel throughput/RTT/loss) and expose typed results over JSI with the field names of note 3. Stock clients keep the JS package unchanged.

## Performance opportunities

None applies. One-shot measurement at call setup; no per-packet or per-message work, and it never runs during a call (docs/10-performance-playbook.md#5).

## Tests and fixtures

none. No upstream spec exists for this wrapper (no `PreCallTest.spec.ts` under modules/statistics). A native reimplementation would need a two-peer fixture through a local TURN relay; out of scope for this record.

## Open questions

none.
