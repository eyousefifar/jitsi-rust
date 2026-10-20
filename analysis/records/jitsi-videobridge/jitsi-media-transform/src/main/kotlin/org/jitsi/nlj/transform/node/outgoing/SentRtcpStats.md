---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/SentRtcpStats.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/SentRtcpStats.kt
lang: kt
loc: 46
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-010]
touchpoints: [RTCP]
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpPacket.kt]]"
---

## Purpose

Counts outgoing RTCP packets by their concrete class name. The counts surface in node stats and the stats JSON as `num_<Type>_tx`. It is an observer only; it never modifies packets.

## In the system

`RtpSenderImpl` places it in the outgoing RTCP pipeline after `KeyframeRequester` and before the RTCP sender-SSRC setter (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:204). Every RTCP packet this endpoint sends passes through it once.

## Behavior notes

1. State is a `ConcurrentHashMap<String, Int>` keyed by the RTCP packet class's simple name (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/SentRtcpStats.kt:26).
2. `observe` casts the packet to `RtcpPacket` and increments the class-name counter atomically (SentRtcpStats.kt:28-31).
3. Both node stats and stats JSON emit one `num_<ClassName>_tx` number per key (SentRtcpStats.kt:33-43).

## Rust design

A sync `ObserverNode`. Replace the string-keyed map with an enum-keyed counter array: the Rust RTCP model already has a closed `RtcpType` enum, so `sent_counts: [u64; N]` indexed by discriminant. Snapshot for the stats endpoint (R-mx-010) renders the same `num_<Type>_tx` keys with stable, upstream-matching type names so `/colibri/stats` consumers see familiar fields. No locks: the RTCP pipeline runs on the endpoint's ordered task (R-mx-006).

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): RTCP is per-interval, not per-packet; cost is one map probe per RTCP packet. Nothing applies at packet-path scale. The enum-counter change below is a hygiene item, not a measured win.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Enum-indexed counters instead of string-keyed map | Removes per-packet string hashing and an allocation risk on first-seen types | low | Checklist item 1: string keys allocate and hash; a closed enum makes the operation an array increment |

## Tests and fixtures

No dedicated upstream test exists (unverified: none found in `src/test/.../outgoing/`). Acceptance: a unit test sending SR, RR, and NACK packets and asserting the three counters. Reason for empty `tests_to_port`: upstream has no test file for this class.

## Open questions

none
