---
id: lib-jitsi-meet:modules/e2eping/e2eping.ts
repo: lib-jitsi-meet
path: modules/e2eping/e2eping.ts
lang: ts
loc: 406
kind: source
priority: 2
target: client
subsystem: client.connectivity
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: ["https://jitsi.org/protocol/colibri"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:service/e2eping/E2ePingEvents.ts]]"
---
## Purpose

`E2ePing` measures end-to-end RTT between participants through the bridge channel (data channel or websocket) using `e2e-ping-request`/`e2e-ping-response` endpoint messages (lib-jitsi-meet:modules/e2eping/e2eping.ts:209-223, 14-20).

## In the system

Constructed by `JitsiConference` when the `e2eping` config is present. Messages travel via `sendEndpointStatsMessage`-style callback injected at construction; events come out as `E2E_RTT_CHANGED` (lib-jitsi-meet:modules/e2eping/e2eping.ts:239-279, 193-194).

## Behavior notes

1. Defaults: 5 requests per participant, 250 messages/s conference-wide budget, disabled beyond 200 participants (lib-jitsi-meet:modules/e2eping/e2eping.ts:25-36, 250-264).
2. Ping direction is deduplicated per pair by string comparison of endpoint ids: only the endpoint with the lexicographically greater id pings (lib-jitsi-meet:modules/e2eping/e2eping.ts:323-328).
3. Inter-ping delay spreads the conference-wide budget: it computes endpoint pairs times requests, divides by the messages/s budget, then randomizes between 0.5x and 1.5x with a 1 s floor (lib-jitsi-meet:modules/e2eping/e2eping.ts:121-132).
4. The reported RTT is the minimum across responses; measurement stops after `numRequests` responses or after twice that many requests without enough answers (lib-jitsi-meet:modules/e2eping/e2eping.ts:170-203).
5. Request ids start at 1 so id truthiness validates messages, and any request with a truthy id gets a response even from endpoints that do not ping (lib-jitsi-meet:modules/e2eping/e2eping.ts:88-90, 361-375).
6. Pings start only after `CONFERENCE_JOINED` so the apparent conference size used by the delay model is correct (lib-jitsi-meet:modules/e2eping/e2eping.ts:281-288).

## Rust design

No port. Client behavior reference for the `bridge` crate: e2e ping messages ride the bridge endpoint-message path, so a load test or the conformance client must forward them unmodified. The rate-budget math documents the expected data-channel load per conference size.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Server-side RTT synthesis: the bridge could answer e2e pings or sample one-hop RTT, cutting O(n^2) message pairs | Removes quadratic message growth at 100+ endpoints | Changes measured RTT semantics; stock clients must still see the same events | docs/10-performance-playbook.md#5 item 5: what breaks first at 10x is the pair-count message volume |

## Tests and fixtures

No upstream unit test for this file. Port the delay formula and the min-RTT/stop rules as Rust unit tests for a bridge-channel load model. Fixture: one `e2e-ping-request`/`response` data-channel capture pair. Not required by this record alone.

## Open questions

none
