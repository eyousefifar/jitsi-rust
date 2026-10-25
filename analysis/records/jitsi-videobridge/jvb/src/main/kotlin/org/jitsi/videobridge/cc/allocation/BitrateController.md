---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt
lang: kt
loc: 348
kind: source
priority: 0
target: bridge
subsystem: media.allocation
status: done
decision: port
risk: medium
requirements: [R-mx-004, R-mx-006]
touchpoints: ["ReceiverVideoConstraintsMessage"]
rust_crates: [tokio, tracing]
perf_items: 2
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerTest.kt", "jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerTraceTest.kt", "jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerPerfTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocator.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/PacketHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/AllocationSettings.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocation.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/BandwidthProbing.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/config/BitrateControllerConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/message/BridgeChannelMessage.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjection.java]]"
---
## Purpose

`BitrateController` is the per-receiving-endpoint coordinator for bandwidth control. It keeps the shim API that used to hold all the logic: it owns a `BandwidthAllocator` (the decision) and a `PacketHandler` (the application), plus the `AllocationSettingsWrapper` and the trust-BWE gate. It also computes the status snapshot used for probing.

## In the system

Constructed once per `Endpoint` with the endpoint's event handler and the conference-ordered endpoint supplier (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:253-273). Its hot-path entry points run inside the transceiver send pre-processor: `transformRtp`/`transformRtcp` per outgoing video packet and SR, `accept` per forwarded video packet (Endpoint.kt:325-360, 1011-1018). BWE arrives from the transceiver event handler (Endpoint.kt:1314-1319). `BandwidthProbing` consumes `getStatusSnapshot` (Endpoint.kt:374; BandwidthProbing.kt:30-36). The `keyframeNeeded` event reaches `conference.requestKeyframe`, whose sender side is budgeted by `KeyframeRequester` (Endpoint.kt:271-272; docs/10 M5). docs/02-media-plane.md#5 and R-mx-004 define the BWE-to-allocation contract.

## Behavior notes

1. The controller tracks `forwardedSources` and total oversending time via `BooleanStateTimeTracker` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt:66-75).
2. `supportsRtx` is set true when an RTX payload type is added; it is an approximation of "supports adaptivity/probing" (BitrateController.kt:80-88, 168-172).
3. `trustBwe` = config `trustBwe` AND `supportsRtx` AND a first BWE was seen AND `timeSinceFirstMedia >= initialIgnoreBwePeriod`; the ignore period exists because REMB ramps slowly, and its default depends on the BWE engine (BitrateController.kt:111-119; BitrateControllerConfig.kt:121-136).
4. `bandwidthChanged` sets `bweSet = true`, logs the time-series point, and forwards to the allocator (BitrateController.kt:137-141).
5. `accept(packetInfo)`: when `packetInfo.layeringChanged` is set, it runs a synchronous allocator update before the accept, so the accept decision uses fresh layer information (BitrateController.kt:144-153).
6. `lastN` setter and `setBandwidthAllocationSettings` push the wrapper's snapshot into the allocator only when it changed (BitrateController.kt:123-129, 174-178).
7. `getStatusSnapshot` sums per-allocation target and ideal bitrates. For ideal it uses the VLA target bitrate first when `use-vla-target-bitrate` is on; it collects active primary SSRCs (dropping negatives) and whether any source sits below its ideal layer (BitrateController.kt:202-241).
8. The inner `BitrateAllocatorEventHandler` applies a new allocation to the `PacketHandler`, updates `forwardedSources` (firing `forwardedSourcesChanged` on change), updates the oversending tracker, and re-fires `allocationChanged` for tests (BitrateController.kt:305-321).
9. The `EventHandler` interface exposes `forwardedSourcesChanged`, `effectiveVideoConstraintsChanged`, `keyframeNeeded`, and a default-no-op `allocationChanged` (BitrateController.kt:291-303).
10. `MediaSourceContainer` abstracts an endpoint-like object: id plus an array of `MediaSourceDesc` (BitrateController.kt:338-341). `BitrateControllerStatusSnapshot` is the probing payload (BitrateController.kt:343-348).

## Rust design

`BitrateController` struct owned by the endpoint task, composed of `BandwidthAllocator`, `PacketHandler`, and `AllocationSettingsState` (R-mx-006: all calls stay on the endpoint's ordered path). The `EventHandler` trait with the four callbacks replaces `SyncEventEmitter`; callbacks run inline because upstream fires them synchronously (BitrateController.kt:59, 305-331). `trust_bwe` becomes a method computing fact 3's conjunction; `bwe_set` and `first_media` live in `PacketHandler`. The status snapshot returns a plain struct consumed by `bridge::cc` probing. Keep the layering-changed synchronous update (fact 5) — packet ordering makes it correctness, not an optimization. Time-series logging uses `tracing` behind a level check, replacing the `TimeSeriesLogger` calls (BitrateController.kt:76-78, 243-289).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): `accept`/`transformRtp` run per forwarded video packet (R-mx-006 hot path); the rest is control path. The controller itself adds only a branch and a delegate call per packet (BitrateController.kt:144-156).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Bit-flag `layeringChanged` on `PacketInfo` kept as a plain bool; controller must not allocate on the accept path | Zero per-packet allocation through the shim | low | Checklist item 1: any per-packet heap work here multiplies by full conference fan-out |
| Debounce `layeringChanged`-triggered updates to once per batch of packets already queued | Fewer synchronous allocator runs during layer churn | medium | Checklist item 5: a simulcast keyframe burst sets the flag on many packets in a row; correctness requires the update before accept of the changed stream only — must keep exact ordering |

## Tests and fixtures

Port `BitrateControllerTest` (end-to-end behavior including layering-change updates, forwarded sources, keyframe requests), `BitrateControllerPerfTest` (benchmark gate), and `BitrateControllerTraceTest` (allocation-change churn bound, lines 55-78). No wire fixture needed.

## Open questions

1. `oversendingTimeTracker` (`BooleanStateTimeTracker`) has no upstream record yet; its semantics must be ported when that utility gets its record. resolved: analyzed from source — `BooleanStateTimeTracker` accumulates `totalTimeOn`/`totalTimeOff` across flips and `totalTimeOn()` adds the in-progress on-interval live (`totalTimeOn + between(mostRecentStateChange, now)` while state, jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/util/BooleanStateTimeTracker.kt:24-33, lock-guarded); upstream has its own test at jvb/src/test/kotlin/org/jitsi/videobridge/util/BooleanStateTimeTrackerTest.kt — port both.
