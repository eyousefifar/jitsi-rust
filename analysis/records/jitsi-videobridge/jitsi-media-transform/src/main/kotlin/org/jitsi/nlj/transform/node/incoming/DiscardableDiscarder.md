---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/DiscardableDiscarder.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/DiscardableDiscarder.kt
lang: kt
loc: 54
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-007]
touchpoints: [RTP]
rust_crates: []
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/PerSsrcMapCapTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ResumableStreamRewriter.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/PaddingTermination.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoMuteNode.kt]]"
---

## Purpose

Drops RTP packets that an upstream node marked `shouldDiscard`, and rewrites the RTP sequence numbers of the surviving packets so the receiver sees no gap. All rewriting logic lives in [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ResumableStreamRewriter.kt]]; this node is the per-SSRC holder and the drop point.

## In the system

`RtpReceiverImpl` builds two instances: `silenceDiscarder` with `keepHistory=false` on the audio path, and `paddingOnlyDiscarder` with `keepHistory=true` on the video path (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:126-127). The audio one runs after the media-type demux, before the audio bitrate calculator (RtpReceiverImpl.kt:240-242). The video one runs after the retransmission requester and before the video parser (RtpReceiverImpl.kt:252-253). `shouldDiscard` is set by `PaddingTermination` (padding-only packets), `AudioLevelReader` (silence), and `VideoMuteNode` (jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/PaddingTermination.kt:44; AudioLevelReader.kt:84-93; VideoMuteNode.kt:16). Sequence continuity is the receiver-visible invariant of docs/02-media-plane.md#4.4.

## Behavior notes

1. Non-RTP packets pass through unchanged (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/DiscardableDiscarder.kt:36-37).
2. One `ResumableStreamRewriter` per SSRC, created on first sight, stored in an LRU-bounded synchronized map of at most 1024 SSRCs (DiscardableDiscarder.kt:30-39, 50-53).
3. The rewriter is always invoked, also for discarded packets, so the accept/drop decision is recorded before the drop (DiscardableDiscarder.kt:38-39).
4. When `shouldDiscard` is true the node returns null, which removes the packet from the pipeline (DiscardableDiscarder.kt:41-48).

## Rust design

A transformer node owning `HashMap<u32, ResumableStreamRewriter>` with explicit LRU eviction at the same 1024 cap. The endpoint task is the only accessor, so the synchronized map and `computeIfAbsent` become a plain entry API (R-mx-006). Keep the always-rewrite-then-drop order of fact 3: the rewriter's history must record drops even when the packet is subsequently removed. Port the rewriter itself from its own record; nothing else changes.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations zero (one map probe per packet after the entry exists); copies zero; locks one synchronized-map acquire per packet; syscalls none; at 10x scale the 1024-SSRC cap bounds memory, and eviction of a live SSRC only costs a new rewriter (no history). Technique: S3.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Per-endpoint-owned HashMap instead of a synchronized LRU map | Removes one lock acquire per packet | low | Ordered per-endpoint processing (R-mx-006) already serializes access (docs/10#2 S3) |

## Tests and fixtures

`decision: port` without `tests_to_port`: coverage comes from `ResumableStreamRewriterTest` (listed in the rewriter record) plus receive-pipeline integration tests that mark packets `shouldDiscard` and assert the surviving sequence numbers. No wire fixture needed; the node adds no parsing.

## Open questions

none
