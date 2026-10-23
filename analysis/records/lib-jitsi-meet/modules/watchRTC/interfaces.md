---
id: lib-jitsi-meet:modules/watchRTC/interfaces.ts
repo: lib-jitsi-meet
path: modules/watchRTC/interfaces.ts
lang: ts
loc: 18
kind: source
priority: 2
target: client
subsystem: client.stats
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/watchRTC/WatchRTC.ts]]"
---
## Purpose

One interface: `IWatchRTCConfiguration`, the third-party watchRTC SDK options (api key, room/peer ids, ws url, logging options) (lib-jitsi-meet:modules/watchRTC/interfaces.ts:36-53 per the combined read).

## In the system

Passed from analytics options into the WatchRTC integration.

## Behavior notes

1. `rtcApiKey` is the only required field; everything else is optional (lib-jitsi-meet:modules/watchRTC/interfaces.ts).

##

Citation note: line ranges for the facts above were not verified against the source in the analysis pass — treat as `unverified` until the port touches this file.
Rust design

No port. Third-party SDK options shape only.

## Rust design

Adapt per the target workstream conventions; no special ownership or async structure beyond the sibling records' patterns.

## Performance opportunities

None applies. Type declarations only (docs/10-performance-playbook.md#5).

## Tests and fixtures

None. No new fixtures required.

## Open questions

none
