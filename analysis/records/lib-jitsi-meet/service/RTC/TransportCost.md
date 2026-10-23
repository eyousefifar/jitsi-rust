---
id: lib-jitsi-meet:service/RTC/TransportCost.ts
repo: lib-jitsi-meet
path: service/RTC/TransportCost.ts
lang: ts
loc: 42
kind: source
priority: 2
target: client
subsystem: client.connectivity
status: done
decision: adapt
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["service/RTC/TransportCost.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts]]"
  - "[[lib-jitsi-meet:modules/statistics/RTPStatsCollector.js]]"
---
## Purpose

The ICE path cost model: `DIRECT=0`, `RELAY_UDP=1`, `RELAY_TCP=2`, plus `getTransportCost` deriving the cost from a selected candidate.

## In the system

Consumed by `JitsiConference.ts` (P2P quality fallback), `modules/RTC/TraceablePeerConnection.ts`, and `modules/statistics/RTPStatsCollector.js`.

## Behavior notes

1. A missing candidate yields null (undetermined); a non-relay candidate yields DIRECT (lib-jitsi-meet:service/RTC/TransportCost.ts:25-31).
2. For a relay, only `relayProtocol` describes the client-to-TURN leg: `udp` gives RELAY_UDP, `tcp`/`tls` give RELAY_TCP; the candidate's own protocol reads udp even for TCP allocations (lib-jitsi-meet:service/RTC/TransportCost.ts:33-41).
3. When `relayProtocol` is missing, the gathering URL is the fallback: `transport=tcp` or a `turns:` scheme implies TCP; otherwise the cost stays null (lib-jitsi-meet:service/RTC/TransportCost.ts:34-41).

## Rust design

Port as a pure function into the client Rust core; the P2P fallback decision table in `JitsiConference.spec.ts` consumes it. Twelve upstream vectors map 1:1 to Rust cases.

## Performance opportunities

None applies. Once per stats poll per peerconnection (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port the 12-case table from `service/RTC/TransportCost.spec.ts` directly.

## Open questions

none.
