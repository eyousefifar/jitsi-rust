---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDParser.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDParser.kt
lang: kt
loc: 179
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-002, R-mx-007]
touchpoints: [RTP, AV1 dependency descriptor]
rust_crates: []
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacketTest.kt", "jvb/src/test/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionTest.kt"]
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/VideoCodecParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtension.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/TreeCache.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/IndexTracker.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionContext.kt]]"
---
## Purpose

AV1-DD stream-level parser. It keeps, per SSRC, a bounded history of template dependency structures so each packet parses against the structure in force at its sequence number. When the active decode targets change (or a structure change is noticed late), it rebuilds the encoding's layer graph from the packet's descriptor.

## In the system

`VideoParser` builds it per source and calls `createFrom` (packet upgrade) before `parse` (layer maintenance) (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt:97-108, 170-172). It extends [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/VideoCodecParser.kt]] and produces [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacket.kt]]. Structure history uses `TreeCache` over monotonic indexes from `RtpSequenceIndexTracker` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDParser.kt:146-160; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/IndexTracker.kt). The jvb `SsrcCache` separately consults per-SSRC DD state when merging streams (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacket.kt]] record); that consumer is not re-derived here.

## Behavior notes

1. `ddStateHistory` is an access-ordered LRU map of at most 500 SSRCs; each entry is a `TemplateHistory` of at most 500 entries (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDParser.kt:46, 138-140).
2. `createFrom`: look up (or create) the SSRC's history, fetch the entry before the packet's sequence index, and clone its structure as the parse context; `Av1DDPacket` is then constructed with that prior structure (Av1DDParser.kt:48-57).
3. When the packet carries a new template dependency structure, it is inserted keyed by sequence index; `structureChanged` compares the new `templateIdOffset` with the prior structure's (Av1DDParser.kt:59-69).
4. Time-series logging runs only when trace is enabled, and includes ssrc/seq/timestamp, frame facts, template id, and structure identities (Av1DDParser.kt:71-97).
5. `parse` warns and returns when the SSRC's history vanished between `createFrom` and `parse` — the upstream comment suspects SSRC churn (Av1DDParser.kt:102-110).
6. When the packet advertises `activeDecodeTargets` and `updateDecodeTargets` reports a change: set `layeringChanged`, rebuild layers via `Av1DDPacket.getScalabilityStructure(eid)`, commit with `source.setEncodingLayers`, and clear the layers of every signaled encoding whose SSRC has no history (Av1DDParser.kt:112-135; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt:160-164).
7. `TemplateHistory.get(seqNo)` maps the 16-bit sequence number to a monotonic index and returns the history entry strictly before it (Av1DDParser.kt:152-155).
8. `updateDecodeTargets` ignores updates older than the latest applied index; a change is reported when the bitmask differs from the latest, or the entry at this index was itself a structure change (Av1DDParser.kt:164-173).

## Rust design

`struct Av1DdParser { state_history: LruCache<u32, TemplateHistory> }` with `struct TemplateHistory { index_tracker: RtpSequenceIndexTracker, history: TreeCache<Av1DdInfo>, latest_decode_targets: i32, latest_decode_target_index: i64 }`. Port `TreeCache` and `IndexTracker` as their own modules (both have upstream tests). The LRU (jicoco `LRUCache`, not in `reference/`) is replaced by `hashlink::LinkedHashMap` or a small hand-rolled LRU with the same access-order eviction at 500 entries. `createFrom` returns the packet; `parse` takes `&mut PacketInfo` plus `&mut MediaSourceDesc`, both owned by the receive-pipeline task (R-mx-006), so the upstream synchronized collections need no locks. Keep fact 5's warn-and-return as a logged no-op; it is a defensive path against SSRC eviction, and eviction still happens at 500 SSRCs.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations per packet — one history map lookup (no allocation), plus a structure clone per keyframe packet (fact 3) and one per `createFrom` prior-structure fetch (fact 2); copies — structure clones only; locks — the upstream LRU is synchronized, the port drops it via task ownership; syscalls — none; at 10x — 500 SSRCs x 500 entries bounds memory; the first cost is structure cloning on keyframes.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Store structures as `Arc` and clone the Arc (immutable after insert) instead of deep-cloning per lookup and insert | Removes two deep structure clones per keyframe packet | low | Inserted structures never mutate (only read as parse context); shared immutable data is what Arc is for (docs/10#5 item 1-2) |

## Tests and fixtures

Port `Av1DDPacketTest.kt` (chained structure packets exercise `createFrom` context) and `Av1DDAdaptiveSourceProjectionTest.kt` (decode-target changes exercise fact 6's rebuild). Fixtures under `rtp/`: an AV1 DD keyframe with a template structure, a following packet, and a packet that changes the active decode-target bitmask. Risk medium; the decode-target-change fixture is the review gate for fact 6.

## Open questions

1. The exact eviction behavior of the jicoco `LRUCache` (access-ordered vs insertion-ordered edge cases at capacity). The port's LRU must evict the same SSRC under the same access sequence. blocked: jicoco's `LRUCache` source is not under `reference/`, and `Av1DDAdaptiveSourceProjectionTest` does not pin the eviction order; needs the jicoco clone or a golden trace of its eviction under a fixed access sequence.
