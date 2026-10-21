---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/AbsSendTimeHeaderExtension.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/AbsSendTimeHeaderExtension.kt
lang: kt
loc: 71
kind: source
priority: 0
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: medium
requirements: [R-mx-003, R-mx-004]
touchpoints: [RTP, abs-send-time]
rust_crates: []
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimatorTest.kt"]
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/AbsSendTime.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimator.kt]]"
---

## Purpose

Codec for the `abs-send-time` RTP header extension (webrtc.org experiment spec): a 3-byte field holding seconds (6 bits) plus 1/64-second fraction (18 bits). Static setters and getters only; no instances.

## In the system

The outgoing node `AbsSendTime` stamps wall-clock send time on every forwarded packet (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/AbsSendTime.kt). The incoming `RemoteBandwidthEstimator` reads it to age arrivals for REMB-style bandwidth estimation (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimator.kt). The bridge is the relay in the middle: it re-stamps on send (see the AbsSendTime node record for the policy), so both sides of this class are on the per-packet path.

## Behavior notes

1. The extension data is exactly 3 bytes (`DATA_SIZE_BYTES = 3`, AbsSendTimeHeaderExtension.kt:36).
2. `setTime` encodes nanoseconds: fraction = (nanos mod 1e9) * 2^18 / 1e9; seconds = (nanos / 1e9) mod 64; value = (seconds << 18) or fraction, masked to 24 bits, written big-endian in 3 bytes (AbsSendTimeHeaderExtension.kt:46-53).
3. The seconds field holds 6 bits, so the absolute time wraps every 64 seconds. Correct interpretation needs a sender-receiver clock mapping; consumers compare against a recent local reference (fact 2 arithmetic; the spec link in the header comment).
4. `getTime` returns an `Instant`: 6-bit seconds plus an 18-bit fraction divided by 0x03ffff (262143, i.e. 2^18 - 1, not 2^18) (AbsSendTimeHeaderExtension.kt:60-69). The off-by-one denominator is upstream behavior; keep or fix deliberately and note the choice in the port review.
5. There is no bounds check: callers must pass an extension with at least 3 data bytes (whole file; addHeaderExtension sizing is the caller's job, e.g. AbsSendTime.kt uses `addHeaderExtension(id, DATA_SIZE_BYTES)`).

## Rust design

Free functions in the extension codec module: `fn set_time(buf: &mut [u8], timestamp_nanos: u64)` and `fn get_time(buf: &[u8]) -> u64` (nanos), mirroring facts 2 and 4 byte-for-byte. Return the value as `u64` nanoseconds rather than `Instant`; the 64-second wrap (fact 3) means absolute-time semantics belong to the caller, which owns the clock mapping. Decide and document the 0x3ffff vs 2^18 denominator (fact 4) with a golden test vector from the spec. No allocation, no error type: out-of-bounds input is a caller bug; `debug_assert!(buf.len() >= 3)`.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations: zero (the Kotlin `Instant` return allocates; the Rust u64 does not).
2. Copies: zero (3-byte in-place write). 3. Locks: none. 4. Syscalls: none, but the stamping node reads the clock once per packet; that is the node's concern, not this file's.
5. At 10x scale: a shift, a multiply, a divide per packet. The division is the only non-trivial op; nothing breaks first.
6. Technique: none applies beyond keeping it allocation-free.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Encode with a reciprocal multiply instead of the division by 1e9 | Saves a few cycles per outgoing packet | low | Compilers do this for constant divisors anyway; only adopt if the AbsSendTime node shows in profiles (docs/10#1: measure first) |

## Tests and fixtures

No dedicated upstream unit test. `RemoteBandwidthEstimatorTest` exercises `getTime` through the estimator (jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimatorTest.kt). Add golden vectors: known nanos -> the exact 3 bytes, and back, as part of the `rtp/` fixture set. Medium risk needs this fixture (docs/11#3.1 rule 4).

## Open questions

- Confirm the 0x03ffff denominator against the webrtc.org spec implementation; upstream Chrome uses 2^18. Resolve by comparing with a Chrome-captured fixture; if they differ, match Chrome (wire compatibility rules, docs/00 R1).
