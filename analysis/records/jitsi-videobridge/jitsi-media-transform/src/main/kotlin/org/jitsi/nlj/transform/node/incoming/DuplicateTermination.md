---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/DuplicateTermination.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/DuplicateTermination.kt
lang: kt
loc: 66
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-001, R-mx-006]
touchpoints: [RTP, RTX]
rust_crates: []
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/PerSsrcMapCapTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RetransmissionRequester.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RetransmissionRequesterNode.kt]]"
---

## Purpose

Drops RTP packets whose (SSRC, sequence number) pair was already seen on this receive pipeline. The main source of such duplicates is retransmissions: the preceding `RtxHandler` restores RTX packets to their original SSRC and sequence number, so a retransmission of an already-received packet looks identical to the original.

## In the system

Only `RtpReceiverImpl` instantiates it, on the video path directly after `RtxHandler` and before the retransmission requester (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:250-251). SRTP decryption itself accepts duplicates (R-mx-001, docs/02-media-plane.md:49), so this node is the single drop point for duplicate media. The class comment names RTX probing as the normal duplicate case (jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/DuplicateTermination.kt:24-30).

## Behavior notes

1. Per SSRC, it keeps an LRU set of the last 1500 sequence numbers; the SSRC map itself is LRU-bounded at 1024 entries (DuplicateTermination.kt:32-42, 62-65).
2. A sequence number already in the set drops the packet and increments `numDuplicatePacketsDropped`; a new number is inserted and the packet passes (DuplicateTermination.kt:44-49).
3. Non-RTP packets cannot reach this node; `packetAs<RtpPacket>` assumes RTP (DuplicateTermination.kt:38-39). The node sits inside the video path of the RTP branch.
4. Stats expose the dropped-duplicate count in both node stats and JSON stats (DuplicateTermination.kt:52-60).

## Rust design

Transformer node: `struct DuplicateTermination { contexts: HashMap<u32, LruCache<u16, ()>>, dropped: u64 }`. A fixed-capacity LRU set of 1500 `u16` sequence numbers per SSRC and a 1024-SSRC cap reproduce facts 1-2 exactly. Owned by the endpoint task; no locks (R-mx-006). The seen-set must be updated in pipeline order, which single-task ownership guarantees. Keep the counter as a plain `u64` exposed through the node-stats snapshot.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations zero after the per-SSRC set exists (upstream's `lruSet` pre-allocates); copies zero; locks none in this class (the plain `LRUCache` here is unsynchronized, unlike `DiscardableDiscarder`'s wrapped map); syscalls none; at 10x scale memory is 1024 SSRCs x 1500 entries, bounded. Technique: S1 style preallocated capacity.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Fixed-ring seen-set per SSRC instead of a generic LRU set | O(1) insert and membership with no map node churn | low | Sequence numbers wrap at 2^16; a 1500-entry window exceeds half the space, so a ring indexed by seq with a generation stamp is equivalent and cheaper (docs/10#2 S1) |

## Tests and fixtures

`decision: port` without `tests_to_port`: no dedicated upstream unit test exists for this node. Cover it in the receive-pipeline integration test: send an original packet, then the same packet restored from RTX, and assert exactly one egress packet and the counter at 1.

## Open questions

- Whether 1500 and 1024 are observable tuning knobs in practice (no config reads here; they are constants). Resolve during porting by keeping the constants module-level and documented.
