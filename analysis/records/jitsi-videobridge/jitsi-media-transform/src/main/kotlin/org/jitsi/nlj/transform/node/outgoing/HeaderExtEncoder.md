---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/HeaderExtEncoder.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/HeaderExtEncoder.kt
lang: kt
loc: 56
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTP, extmap-allow-mixed]
rust_crates: [bytes]
perf_items: 1
tests_to_port: []
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/HeaderExtStripper.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/TccSeqNumTagger.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/HeaderExtensionHelpers.kt]]"
---

## Purpose

Serializes the parsed RTP header extensions of every outgoing packet back into the wire extension block. It is the last node that touches header extensions before SRTP encryption. It also warns when a two-byte extension profile would be sent to a receiver that did not negotiate `extmap-allow-mixed`.

## In the system

`RtpSenderImpl` places it in the outgoing RTP pipeline after `TccSeqNumTagger` and `MidStamper`, right before the pcap writer and SRTP encrypt (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:182-184). All earlier nodes (AbsSendTime, TccSeqNumTagger, MidStamper) operate on parsed extension objects; this node writes them out. docs/02-media-plane.md:63 names it in the header-extension group. The `extmapAllowMixed` flag comes from signaling through the stream store (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt:57, 160-166).

## Behavior notes

1. The node registers an `onExtmapAllowMixedChanged` handler and caches the flag (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/HeaderExtEncoder.kt:31-35).
2. `modify` always calls `encodeHeaderExtensions()` on the packet, which re-serializes all parsed extensions into the buffer's extension block (HeaderExtEncoder.kt:37-40; jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt:306).
3. If the packet has extensions, the node reads the extension profile type. When `extmap-allow-mixed` is false and the profile is not the one-byte label `0xBEDE`, it logs a warning (HeaderExtEncoder.kt:42-51; label constant at jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/HeaderExtensionHelpers.kt:57).
4. The warning does not change the packet. Sending proceeds regardless (HeaderExtEncoder.kt:45-51).

## Rust design

A sync `ModifierNode`. In the Rust `RtpPacket` design, parsed extensions are a small `Vec<HeaderExt>` view over the pooled `BytesMut`; `encode` rewrites the extension block in place when the serialized size is unchanged, and shifts the payload when it grew or shrank (the upstream `RtpPacket` does the same shifting; RtpPacket.kt:260-320). Keep the `extmap-allow-mixed` check as a counter, not a log line per packet: log spam under a mis-negotiated stream is itself an outage. `tracing` at warn level with a rate limit is the safe substitute.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): zero heap allocation when the extension set is byte-identical to the parsed input; one in-buffer rewrite otherwise. No locks or syscalls. At 10x scale the cost is linear in packets; nothing breaks first. Technique S4 applies.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Skip the re-encode when no node mutated the extension set (dirty flag on the packet view) | Removes a full extension-block rewrite per packet in the common case | low | Checklist items 1-2: most forwarded packets keep the stripped, stamped set unchanged after the stripper stage; re-serializing identical bytes is a pure copy |

## Tests and fixtures

No dedicated upstream test exists for this node (unverified: none found in `src/test/.../outgoing/`). The acceptance fixture is one RTP packet with a one-byte extension set (golden bytes before/after encode) plus one with a two-byte profile, under `rtp/`. Reason for empty `tests_to_port`: upstream covers encode through `RtpPacket` tests in the `rtp` module, not through this node.

## Open questions

none
