---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketParser.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketParser.kt
lang: kt
loc: 40
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: replace
risk: low
requirements: [R-mx-006]
touchpoints: [RTP, RTCP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/RtpParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpParsers.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
---

## Purpose

A `TransformerNode` that re-types a raw `Packet` into a more specific one via a caller-supplied function: the parse step of the pipeline. A parse exception drops the packet with a warning instead of killing the pipeline.

## In the system

Two production subclasses: `RtpParser` (raw packet to RTP subclass by payload type, receive path) and `RtcpParsers.CompoundRtcpParser`/`SingleRtcpParser` (receive RTCP path) (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/RtpParser.kt:30; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpParsers.kt:24, 37). The receive tree places `RtpParser` right after the demux, before the audio-level reader (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:213-218).

## Behavior notes

1. `transform` runs the action, writes the returned packet back into `packetInfo.packet`, resets the payload-verification string, and returns the info; any exception is caught, logged as a warning, and the packet is dropped (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketParser.kt:30-37).
2. The drop path goes through `TransformerNode`'s null-return branch, which counts the discard and returns the buffer to the pool (PacketParser.kt:34-36; Node.kt:387-397, 283-286).
3. `resetPayloadVerification` only matters when debug payload verification is on (PacketParser.kt:32; see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]] fact 8).

## Rust design

Replace the class with a parse step inside the stage list that mutates `PacketInfo.kind` plus its parsed sidecar view — the design already committed in the PacketInfo and RtpReceiverImpl records ("parse once into the borrowed view"; [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]; [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]). Reason `replace` is safe (docs/11 rule 3.3): upstream's "re-type by constructing a subclass wrapper" is the copy the port removes; the observable contract is only "a packet that cannot parse is dropped, counted, and its buffer returned" (facts 1-2), which becomes a `Result` match returning `Flow::Dropped`. `RtpParser` and the RTCP parsers keep their payload-type dispatch logic in their own records.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) upstream allocates a new packet object per re-type (the parse constructors in the action); the variant design allocates zero. (2) Upstream copies the buffer on each re-wrap clone; the port parses in place (S4). (3) No locks. (4) No syscalls. (5) At 10x, per-packet parser allocations are part of the first wall; removed by construction. (6) S1/S4 via the shared PacketInfo design — counted in that record, so no separate rows here.

## Tests and fixtures

No dedicated upstream test for the base class; the drop-on-garbage behavior gets a Rust unit test (feed a truncated header, expect `Flow::Dropped` and buffer returned). Subclass behavior is covered by the RtpParser and RTCP records and the module harnesses. No fixtures. `decision: replace` with empty `tests_to_port`: no upstream test targets this class directly.

## Open questions

none
