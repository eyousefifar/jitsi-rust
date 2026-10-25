---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/NetworkTypes.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/NetworkTypes.kt
lang: kt
loc: 322
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: medium
requirements: [R-mx-003]
touchpoints: [transport-cc]
rust_crates: []
perf_items: 2
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkControllerTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/NetworkController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TransportFeedbackAdapter.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/SentPacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AcknowledgedBitrateEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BitrateProber.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayBasedBwe.kt]]"
---
## Purpose

Shared value types of the GoogCC2 stack: config messages (`StreamsConfig`, `TargetRateConstraints`), packet feedback results, network estimates, pacer and probe configs, and the `NetworkControlUpdate` result type. It is the WebRTC `network_types.h` shape (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/NetworkTypes.kt:34-37).

## In the system

Every bandwidthestimation2 type flows through here. `TransportFeedbackAdapter` produces `TransportPacketsFeedback` from RTCP transport-cc reports (TransportFeedbackAdapter.kt:173). `GoogCcNetworkController` consumes the messages and returns `NetworkControlUpdate`; `GoogCcTransportCcEngine` fans the update out to listeners and prober (GoogCcTransportCcEngine.kt:271-307). `PacedPacketInfo` is also attached to outbound packets as probing metadata (NetworkTypes.kt:101-113). Types `Bandwidth` and `DataSize` come from `org.jitsi.nlj.util` (NetworkTypes.kt:20-21).

## Behavior notes

1. `BitrateAllocationLimits` holds min/max allocatable rate and max padding rate. It is declared but unused: `StreamsConfig` still carries the three fields separately behind a TODO (NetworkTypes.kt:44-52, 69-70).
2. `StreamsConfig` fields are all nullable optionals; `atTime` defaults to `Instant.MAX` (NetworkTypes.kt:59-73).
3. `TargetRateConstraints.startingRate` is a `var`, so `GoogCcNetworkController.onNetworkRouteChange` can rewrite it in place (NetworkTypes.kt:75-82; GoogCcNetworkController.kt:80-85).
4. `PacedPacketInfo` uses `-1` sentinels: `kNotAProbe` for the cluster id and defaults for min probes/bytes (NetworkTypes.kt:101-113).
5. `SentPacket` carries send time (`NEVER` sentinel), size, prior unacked data, pacing info, audio flag, transport-wide sequence number, and data in flight (NetworkTypes.kt:118-135).
6. `PacketResult` pairs a `SentPacket` with a receive time; `isReceived()` is `receiveTime.isFinite()`, so `NEVER` means lost (NetworkTypes.kt:161-176). It adds two Jitsi extensions: optional `RtpPacketInfo` (ssrc, RTP sequence, retransmission flag) and `previouslyReportedLost` (NetworkTypes.kt:165-168).
7. `TransportPacketsFeedback.receivedWithSendInfo()` filters to received packets, `lostWithSendInfo()` to lost ones, and `sortedByReceiveTime()` sorts the received subset (NetworkTypes.kt:184-200).
8. `PacerConfig` expresses rates as windows: `dataRate() = dataWindow per timeWindow`, same for padding (NetworkTypes.kt:218-234).
9. `ProbeClusterConfig` defaults `minProbeDelta` to 2 ms (NetworkTypes.kt:236-251).
10. `NetworkControlUpdate` uses null optionals for "not updated"; `atTime` derives from target rate, else first probe cluster, else pacer config (NetworkTypes.kt:270-283). `MutableNetworkControlUpdate` subclasses it with mutable overrides so the controller can accumulate probe lists (NetworkTypes.kt:311-316).
11. "Unset" is encoded three ways: Kotlin nullable, `Instant.MAX`/`MIN`, and the jitsi-utils `NEVER`/`MAX_DURATION` sentinels (NetworkTypes.kt:60, 119, 163, 208-210).
12. `addToTimeSeriesPoint` flattens update fields into diagnostic time-series points (NetworkTypes.kt:285-308).

## Rust design

One `network_types` module of plain structs; no trait objects, no async.

- Replace fact 11's three sentinel systems with `Option<T>` everywhere. Timestamps become a newtype `Ts(i64)` in microseconds since the Unix epoch; `Instant.MAX/MIN/NEVER` become `Option<Ts>` or `Ts::NEVER` constants kept only where arithmetic needs them (GoogCcNetworkController.kt:309-311 compares against sentinels). `Bandwidth`/`DataSize` port as newtypes over `i64` (bps, bytes) with operator overloads, mirroring `org.jitsi.nlj.util.Bandwidth` (Bandwidth.kt:29).
- `StreamsConfig`, `TargetRateConstraints`, `SentPacket` become structs with `Option` fields. `startingRate` needs no `var`: the route-change path returns modified constraints instead of mutating the input (fact 3).
- `PacketResult` is `Copy`-cheap: `SentPacket` by value plus `Option<Ts>` receive time and the two Jitsi extension fields (fact 6). `EcnMarking` is a `#[repr(u8)]` enum.
- `TransportPacketsFeedback` holds one `Vec<PacketResult>`; fact 7's three views become iterator adapters (`iter().filter(|p| p.is_received())`), not allocating methods. `sorted_by_receive_time` returns a `Vec` sorted once where the controller needs it twice (GoogCcNetworkController.kt:377, 380).
- `NetworkControlUpdate` is a single struct with `Option` fields and `probe_cluster_configs: Vec<ProbeClusterConfig>`; fact 10's mutable subclass collapses into the same struct built with `..Default::default()`. Keep `at_time()` as a derived method.
- Name collision: `SentPacketInfo.kt` also defines a bwe2 `PacketInfo` distinct from `org.jitsi.nlj.PacketInfo` (SentPacketInfo.kt:27). In Rust, module paths (`bwe::types` vs `pipeline`) keep them apart; do not re-export both into one namespace.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per feedback report: `receivedWithSendInfo`/`lostWithSendInfo`/`sortedByReceiveTime` each allocate a new `ArrayList` (NetworkTypes.kt:193-199). `GoogCcNetworkController.onTransportPacketsFeedback` triggers at least four such allocations per report (GoogCcNetworkController.kt:313, 342, 352, 377, 380). Iterator adapters make the count zero.
2. Copies: `PacketResult.copy` clones the sent packet (NetworkTypes.kt:178); only used by the feedback adapter.
3. Locks: none.
4. Syscalls: none.
5. At 10x scale: 500 endpoints times roughly 20 transport-cc reports per second times four list allocations is 40k allocations per second of pure overhead. The fix is type-level, not tuning.
6. Technique: S1 discipline (allocation-free iteration) from docs/10-performance-playbook.md#2.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Iterator adapters instead of filtering methods on `TransportPacketsFeedback` | Zero allocation per feedback report on the controller path | low | The data is already in one `Vec`; copying it into filtered `Vec`s per call is pure waste (docs/10#5 item 1) |
| Sort the received list once and reuse it where the controller sorts twice | Removes one O(n log n) sort plus one allocation per report | low | Same input, same key, same call (GoogCcNetworkController.kt:377, 380) |

## Tests and fixtures

No dedicated unit test exists for this file (no NetworkTypesTest in the test tree — verified by grep). The types are exercised by `GoogCcNetworkControllerTest.kt`, which constructs `SentPacket`, `PacketResult`, and `TransportPacketsFeedback` directly (GoogCcNetworkControllerTest.kt:57-72, 100-107). Port that test with the types. No wire fixtures needed.

## Open questions

1. Whether `Bandwidth.INFINITY` participates in arithmetic that depends on its exact double representation. The port must check `org.jitsi.nlj.util.Bandwidth` when that record exists before choosing `i64::MAX` vs `f64::INFINITY` semantics. resolved: it is not a double at all — `Bandwidth` is bps-backed and `INFINITY = Bandwidth(Long.MAX_VALUE)` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Bandwidth.kt:97-99; see analysis/records/jitsi-videobridge/jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Bandwidth.md, corpus complete), and bwe2 uses it only as a min/max sentinel (NetworkTypes.kt:141, 207; AimdRateControl.kt:240, 265), so the Rust port should mirror i64::MAX semantics with saturating comparisons, not f64::INFINITY.
