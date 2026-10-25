---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt
lang: kt
loc: 514
kind: source
priority: 0
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: high
requirements: [R-mx-006, R-mx-007]
touchpoints: [RTCP, PLI, FIR]
rust_crates: [tokio]
perf_items: 3
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/KeyframeRequesterTest.kt"]
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeBudgetConfig.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeCost.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/KeyframeCostTracker.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjection.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/PacketHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/payload_specific_fb/RtcpFbPliPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/payload_specific_fb/RtcpFbFirPacket.kt]]"
---
## Purpose

Handles all outgoing keyframe requests of one sending endpoint: bridge-triggered requests (`requestKeyframe`), translation of forwarded PLI/FIR to what the media sender supports, and aggregation through two rate limits (per receiver per source, and source-wide) plus an optional keyframe-cost budget. docs/02-media-plane.md:141 states the rule; docs/10-performance-playbook.md#4 M5 requires exact semantics ("PLI storms are a self-inflicted outage").

## In the system

Constructed once in `RtpSenderImpl` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:145) and placed in the outgoing RTCP pipeline right after the pluggable RTCP pre-processor (RtpSenderImpl.kt:202-203). Two input paths. Path one: a receiver's PLI/FIR survives `RtcpTermination` as a standalone packet (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt:60-71), the conference routes it to the endpoint that owns the media SSRC (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java:1460-1500), that endpoint accepts it (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:1020-1026), and it reaches `transform` through the send pipeline. Path two: the bitrate controller calls `keyframeNeeded` (Endpoint.kt:268-270) which resolves through `Conference.requestKeyframe` (Conference.java:561-573) to `requestKeyframe(requesterID, mediaSsrc)`. The cost supplier is wired by default to the same transceiver's receiver (`Transceiver.kt:165`); relays replace it (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt:290, 816). docs/07-rust-port-architecture.md#3.3 lists the budgets as a straight port.

## Behavior notes

### Forwarding and translation (transform)

1. Non-PLI/FIR packets pass through untouched; compound packets are skipped by design because `RtcpTermination` already extracted PLI/FIR and locally generated requests are never compound (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt:148-149, 505-514).
2. PLI in: forward unchanged only when the rate limits accept and the sender supports PLI (KeyframeRequester.kt:156-162).
3. FIR in: forward only when FIR is supported and PLI is not; PLI is preferred over FIR when both are supported (KeyframeRequester.kt:164-168). A forwarded FIR gets a new command sequence number and the local sender SSRC, because the bridge owns that sequence space (KeyframeRequester.kt:169-175).
4. When a limit accepted the request but the packet type is not forwardable, the node drops the incoming packet and generates a fresh request instead (`doRequestKeyframe`); otherwise the packet is consumed and null returned (KeyframeRequester.kt:183-187).
5. `doRequestKeyframe` generates a PLI when supported, else a FIR with a fresh command seq; it logs and does nothing when neither is supported (KeyframeRequester.kt:331-353).

### Rate limiting (canSendKeyframeRequest)

6. Requests are refused outright when the sender supports neither PLI nor FIR (KeyframeRequester.kt:201-203).
7. The effective floor is `max(waitInterval, sourceWideMinInterval)` (KeyframeRequester.kt:204). `waitInterval` starts at `minInterval` and shrinks to `min(minInterval, rtt + 10 s)` on RTT updates (KeyframeRequester.kt:68, 444-447).
8. A null requester id (dominant-speaker switch, relayed request) skips only the per-receiver limit; the source-wide limit still applies (KeyframeRequester.kt:206-219).
9. Per-receiver limit: one `RateLimit(minInterval, maxRequests, maxRequestInterval)` per (requester, SSRC) (KeyframeRequester.kt:210-219). Source-wide limit: one `RateLimit(sourceWideMinInterval, sourceWideMaxRequests, sourceWideMaxRequestInterval)` per SSRC (KeyframeRequester.kt:228-234).
10. Limits record a request only when both accept. A receiver re-requests on every packet; if source-wide-dropped requests counted against its per-receiver limit, it would exhaust it and stay silent for `max-request-interval` after the source-wide limit reopens (KeyframeRequester.kt:251-256, comment at 251-254).
11. Budget interval: the source-wide check uses `max(lastSourceWideLimits[ssrc].budgetInterval, floor)`, so config changes to the floor apply at once (KeyframeRequester.kt:238).
12. The cost supplier runs only when a request is sent, once per request, outside the limiter lock, keeping the per-packet path free of cost lookups (KeyframeRequester.kt:283-288; asserted in KeyframeRequesterTest.kt:277-289).
13. `sourceWideLimit` computes `cost.intervalAt(maxBitrateFraction)` capped at `maxInterval`; a null cost or null interval leaves the plain floor (KeyframeRequester.kt:294-306). See [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeCost.kt]] fact 3 and [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeBudgetConfig.kt]] facts 2-3.
14. One sent request resolves every recorded waiter on that source; waiters are recorded per requester when a budget-lengthened limit drops a request the floor alone would have accepted (KeyframeRequester.kt:119-133, 241-246, 268-280).
15. API path: `requestKeyframe(requesterID, mediaSsrc)` defaults the SSRC to the first of `primaryMediaSsrcs` and counts API requests and drops (KeyframeRequester.kt:316-329).
16. `SetLocalSsrcEvent` for video records the local SSRC used when forwarding FIR (KeyframeRequester.kt:355-363).

### Configuration and stats

17. Defaults: `min-interval = 200 ms`, `max-requests = 3` per `max-request-interval = 10 s` (per receiver); `source-wide-min-interval = 2 s`, `source-wide-max-requests = 1` per `source-wide-max-request-interval = 2 s`; the rationale text ties the source-wide values to encoder budget and VP9 K-SVC degradation (jitsi-videobridge:jitsi-media-transform/src/main/resources/reference.conf:69-87).
18. Counters distinguish forwarded/generated/dropped per type, per-limiter drops, floor vs budget-lengthened sends, and bridge-generated (`api`) subsets; `getNodeStats` snapshots waiter counts under the limiter lock (KeyframeRequester.kt:70-146, 367-404). `KeyframeRequesterStats` exposes six counters for bridge-wide aggregation (KeyframeRequester.kt:431-442).
19. The `RateLimit` windowing algorithm itself (jitsi-utils) is `unverified` — blocker: jitsi-utils source is not cloned under `reference/`, so the corpus does not include it. Its constructor and `wouldAccept(now, interval)` / `record(now)` surface are verified from this file.

## Rust design

One `KeyframeRequester` owned by the endpoint's send task; no shared locks. Upstream's `keyframeLimiterSyncRoot` defends the maps against stats threads and API calls from other threads (KeyframeRequester.kt:63-65, 400); in the port, the endpoint task owns everything and publishes counters through an atomic snapshot, so the mutex disappears (R-mx-006, docs/10#2 S3).

Types: `HashMap<(EndpointId, Ssrc), RateLimit>` and `HashMap<Ssrc, RateLimit>` with the same unbounded growth as upstream (per-receiver entries accumulate for the conference lifetime; see Open questions). `RateLimit` is ported as its own module with the exact `default_min_interval`/`max_requests`/`interval` semantics once jitsi-utils is inspected (fact 19). FIR sequence numbering stays a per-requester `AtomicU32` so colibri health checks and relayed paths keep one space.

The timer-free shape stays: PLI/FIR and API calls drive all state transitions; `onRttUpdate` is a setter. Generated packets reuse `crates/protocol` RTCP builders (docs/07 section 3). The stats surface stays two-level (node stats + aggregate struct) because `/colibri/stats` consumers read both (KeyframeRequester.kt:367-442).

Errors: the `else -> throw IllegalStateException` branch (KeyframeRequester.kt:179-180) becomes unreachable with a typed `PliOrFir` enum in Rust.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations per RTCP packet are zero except `computeIfAbsent` map boxes on first sight of a requester/SSRC (KeyframeRequester.kt:211-234); no data copies; one lock acquire per packet (fact 10's syncRoot) even for pass-through packets; no syscalls; at 10x scale the per-receiver maps grow without bound and dominate memory.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Endpoint-task ownership replaces `synchronized` maps with plain maps | Removes one lock acquire per forwarded RTCP packet and from `getNodeStats` | low | Per-endpoint ordered processing (R-mx-006) already serializes the request path; the lock only defends stats reads (docs/10#2 S3) |
| Keep the cost lookup off the request path exactly as upstream (once per sent request) | Protects the RTCP pipeline from receive-side measurement | low | Fact 12; the design already does this, the port must not regress it (docs/10#4 M5) |
| Cap or LRU the per-receiver limiter map | Bounds memory per endpoint at many receivers | medium | Upstream bound the source maps (1024 elsewhere) but not this one; eviction policy is an observable-behavior change needing a fixture test |

## Tests and fixtures

Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/KeyframeRequesterTest.kt` (397 lines) wholesale with a fake clock: per-receiver and source-wide limiting, no-requester-id sharing (lines 160-181), dropped requests not counting against the other limit (lines 184-221), and all budget contexts including the 2666 ms derived interval, the 4 s cap, and supplier call counting (lines 222-300). Fixtures under `fixtures/rtcp/`: one captured PLI and one FIR (wire bytes) to verify generated-packet encoding, since risk is high.

## Open questions

1. The `RateLimit` algorithm (jitsi-utils `RateLimit.java`) is not in the corpus; the exact sliding-window semantics must be read from jitsi-utils before porting fact 9. blocked: jitsi-utils clone not under `reference/` (no `RateLimit.java` to read); add the clone or capture its sliding-window behavior in a fixture test.
2. Whether the per-receiver limiter map needs eviction upstream (it does not bound it). Record the chosen policy against the M3 bot-mesh gate (docs/10 section 6). resolved: upstream never evicts — `perReceiverKeyframeLimiter` is only populated via `computeIfAbsent` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt:63, 212-219) and has no removal path (grep); the Rust port should evict per-receiver limiters on endpoint teardown to avoid the unbounded growth upstream tolerates.
