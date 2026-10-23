---
id: lib-jitsi-meet:service/RTC/TransportCost.spec.ts
repo: lib-jitsi-meet
path: service/RTC/TransportCost.spec.ts
lang: ts
loc: 32
kind: test
priority: 2
target: client
subsystem: client.connectivity
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["service/RTC/TransportCost.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:service/RTC/TransportCost.ts]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
---
## Purpose

Tests `getTransportCost` over a 12-case table covering every candidate shape the ICE stats can report.

## In the system

Karma unit test driving the pure function in `service/RTC/TransportCost.ts`.

## Behavior notes

1. Host/srflx/prflx candidates cost DIRECT; a missing candidate costs null (undetermined) (lib-jitsi-meet:service/RTC/TransportCost.spec.ts:10-13).
2. Relays cost by `relayProtocol` (udp vs tcp/tls); without it, the gathering URL decides: `transport=tcp` or `turns:` implies RELAY_TCP, `transport=udp` with no protocol stays null (lib-jitsi-meet:service/RTC/TransportCost.spec.ts:14-24).
3. A relay with neither relayProtocol nor url stays undetermined (lib-jitsi-meet:service/RTC/TransportCost.spec.ts:24).

## Rust design

Port the table verbatim into the client Rust core; it feeds the P2P quality fallback decision (JitsiConference.spec record).

## Performance opportunities

None applies. Pure function per stats poll (docs/10-performance-playbook.md#5).

## Tests and fixtures

Direct port; the case table is already data-driven in the source.

## Open questions

none.
