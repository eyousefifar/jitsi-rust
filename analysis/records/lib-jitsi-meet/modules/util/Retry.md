---
id: lib-jitsi-meet:modules/util/Retry.ts
repo: lib-jitsi-meet
path: modules/util/Retry.ts
lang: ts
loc: 14
kind: source
priority: 2
target: client
subsystem: client.util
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
  - "[[lib-jitsi-meet:modules/xmpp/XmppConnection.ts]]"
---
## Purpose

One function: `getJitterDelay(retry, minDelay = 500, base = 2)` computes exponential backoff with jitter (lib-jitsi-meet:modules/util/Retry.ts:12-14).

## In the system

Used by reconnection flows such as the XMPP connection retry logic.

## Behavior notes

1. Delay is `minDelay + random * (2^retry * 1000 - minDelay)`, floored; growth is exponential in the retry count with uniform jitter over the whole interval (lib-jitsi-meet:modules/util/Retry.ts:12-14).

## Rust design

No port. Rust analog: `backoff`-style jittered delay; keep the exact formula for reconnect-timing parity in conformance tests.

## Performance opportunities

None applies. One multiplication per retry decision (docs/10-performance-playbook.md#5).

## Tests and fixtures

None. No new fixtures required.

## Open questions

none
