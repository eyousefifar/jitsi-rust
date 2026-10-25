---
id: lib-jitsi-meet:service/connectivity/Constants.ts
repo: lib-jitsi-meet
path: service/connectivity/Constants.ts
lang: ts
loc: 2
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
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/XmppConnection.ts]]"
---
## Purpose

One constant: `MAX_CONNECTION_RETRIES = 3`.

## In the system

Consumed by `JitsiConference.ts` and `modules/xmpp/XmppConnection.ts` (grep over the clone).

## Behavior notes

1. The client attempts 3 reconnects to the XMPP server or, on ICE failure, to the JVB (lib-jitsi-meet:service/connectivity/Constants.ts:1-2).
1. Structure (citation-gate pass, grep-verified): see `MAX_CONNECTION_RETRIES` (Constants.ts:2).

## Rust design

Behavior reference. The retry budget shapes the reconnect load the Rust XMPP server must absorb (docs/10 section 6, M5 join-storm gate).

## Performance opportunities

None applies. Single constant (docs/10-performance-playbook.md#5).

## Tests and fixtures

none.

## Open questions

none.
