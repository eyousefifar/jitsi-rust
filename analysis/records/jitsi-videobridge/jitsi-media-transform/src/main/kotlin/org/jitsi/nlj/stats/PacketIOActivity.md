---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/PacketIOActivity.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/PacketIOActivity.kt
lang: kt
loc: 64
kind: source
priority: 0
target: bridge
subsystem: media.observability
status: done
decision: port
risk: low
requirements: [R-mx-006, R-mx-010]
touchpoints: [RTP, RTCP, ICE]
rust_crates: [tokio]
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/PacketIOActivityTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ThreadSafeVetoable.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/InstantUtils.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceTransport.kt]]"
---

## Purpose

Three monotonic timestamps that record the last RTP/RTCP packet received, the last sent, and the last ICE consent refresh. Derived getters fold them into "last RTP activity", "last incoming activity", and "last activity" (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/PacketIOActivity.kt:25-64). This is the input to endpoint expiry.

## In the system

`Transceiver` owns one instance per endpoint and stamps it on every received and sent packet (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:85, 182, 191). `Endpoint` stamps `lastIceActivityInstant` from the ICE consent callback and exposes `lastIncomingActivity` from it (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:505, 880-881). `Endpoint.shouldExpire` reads that value to decide timeout expiry (Endpoint.kt:953-975). Monotonicity comes from `threadSafeVetoable`, which rejects writes that are not after the old value (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ThreadSafeVetoable.kt:26).

## Behavior notes

1. Each of the three fields starts at `NEVER` and only moves forward; a late write is vetoed (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/PacketIOActivity.kt:29-45).
2. The derived getters take the maximum of the base fields with `latest` (PacketIOActivity.kt:50-63; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/InstantUtils.kt:21).
3. `lastIncomingActivityInstant` includes ICE consent, so an endpoint that sends only STUN stays alive (PacketIOActivity.kt:56-57; Endpoint.kt:505).

## Rust design

Port as `PacketIoActivity { last_received: Instant, last_sent: Instant, last_ice: Instant }` with `Option<Instant>` or a `NEVER` sentinel. The fields live inside the endpoint's transceiver state. With per-endpoint task ownership (R-mx-006) the vetoable wrapper becomes a plain compare-and-swap-free assignment on one thread, plus an `AtomicU64` (millis since epoch) if the expiry check reads cross-task; the expiry scheduler is the only cross-task reader, so atomics suffice and no lock is needed.

Keep fact 3 exactly: ICE consent must refresh incoming activity, or stock clients behind consent-freshness-only paths would be expired mid-call.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): one field write per packet, no allocation, no syscall. Item 3 is the only concern:

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Atomic-millis fields instead of a synchronized vetoable delegate (fact 1) | Removes lock traffic on every packet write | low | Endpoint task is the sole writer; the veto only guards against clock regress, which a `fetch_max` on `AtomicU64` provides lock-free (docs/10#2 S3) |

## Tests and fixtures

Port `PacketIOActivityTest` (jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/PacketIOActivityTest.kt). It covers the monotonic veto and the derived getters. No fixture needed.

## Open questions

none
