---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/KeyframeRequesterTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/KeyframeRequesterTest.kt
lang: kt
loc: 397
kind: test
priority: 2
target: bridge
subsystem: media.rtcp
status: done
decision: port  # this file IS the test
risk: high
requirements: [R-mx-006, R-mx-007]
touchpoints: [RTCP, PLI, FIR]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeCost.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/resources/node/NodeTestExtensions.kt]]"
---

## Purpose

The acceptance oracle for `KeyframeRequester`: PLI/FIR selection, the two-level (per-receiver, source-wide) suppression ladder, and the keyframe-budget interval math, all against a `FakeClock`.

## In the system

Listed in the `tests_to_port` of `KeyframeRequester` and `KeyframeCost`. Uses `onOutput` to capture sent packets.

## Behavior notes

1. A request without SSRC sends PLI for the first video SSRC (123); with SSRC it sends PLI for that SSRC (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/KeyframeRequesterTest.kt:90-107).
2. Re-request inside the 200 ms per-receiver interval for the same SSRC sends nothing; a different SSRC still sends; after the 3 s source-wide interval expires the same SSRC sends again (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/KeyframeRequesterTest.kt:108-137).
3. PLI unsupported falls back to FIR; both unsupported sends nothing (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/KeyframeRequesterTest.kt:140-157).
4. Requests with no requester id share the source-wide limit with attributed ones; 4 rapid anonymous requests send 1 (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/KeyframeRequesterTest.kt:160-182).
5. Drops at one limit never consume the other: a per-receiver drop leaves the source-wide limit closed, and requests the source-wide limit dropped do not count against the receiver's budget (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/KeyframeRequesterTest.kt:184-220).
6. Budget on: 480000 bits at 1.2 Mbps yields interval 2666 ms (> 2 s floor), capped at 4 s at 100 kbps; high bitrate falls back to the floor; the cost supplier runs only when a request is actually sent (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/KeyframeRequesterTest.kt:222-313).
7. Budget stats split forwarded PLIs from API-originated requests in `*_api` counters, and one sent request resolves every waiting requester, attributed per origin (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/KeyframeRequesterTest.kt:341-376).
8. Budget disabled: the same cost supplier is ignored and the 2 s floor rules (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/KeyframeRequesterTest.kt:380-388).

## Rust design

Port in `crates/bridge::nlj::rtcp::keyframe_requester::tests` with an injected `MockClock` (`Arc<AtomicU64>` millis). Port the ladder as separate `#[test]`s preserving upstream timing numbers: 200 ms receiver floor, 2 s source floor, 3 s source-wide expiry, 10 s/3-request receiver window, 4 s budget max, 15% keyframe fraction, 2666 ms derived interval. Safe: pins client-visible suppression timing.

## Performance opportunities

none applies — a test file.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

Port target: `crates/bridge::nlj::rtcp::keyframe_requester::tests`. Vectors worth keeping: SSRC sets {123,456,789}/{321,654}, KeyframeCost(480_000 bits, 1.2 Mbps / 20 Mbps / 100 kbps), and the stats key names `budget_interval_ms`, `num_requests_dropped_by_budget`, `num_budget_waits_api`, `total_budget_extension_ms=666`. No wire fixtures.

## Open questions

none
