---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ReceiveSsrcStore.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ReceiveSsrcStore.kt
lang: kt
loc: 97
kind: source
priority: 0
target: bridge
subsystem: media.util
status: done
decision: port
risk: medium
requirements: []
touchpoints: [RTP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/SsrcAssociationStore.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/SsrcAssociation.kt]]"
---

## Purpose

Tracks every SSRC signaled as received by one endpoint, split into four views: all receive SSRCs, SSRCs per media type, primary media SSRCs, and primary video SSRCs. It keeps SSRCs that are secondary in an association (for example RTX) out of the primary views (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ReceiveSsrcStore.kt:35-54).

## In the system

Constructed only by `StreamInformationStoreImpl`, wired to the local association store (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt:118). Its `receiveSsrcs` and `primaryMediaSsrcs` sets are the interface properties of [[jitsi-videobridge:.../util/StreamInformation.kt]] (StreamInformation.kt:119-122). Writes arrive from `Transceiver.addReceiveSsrc`/`removeReceiveSsrc`; reads serve `Transceiver.receivesSsrc` and the `receiveSsrcs` getter (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:215-239). Primality comes from [[jitsi-videobridge:.../util/SsrcAssociationStore.kt]].isPrimarySsrc via the handler registered at init (ReceiveSsrcStore.kt:56-58).

## Behavior notes

1. Four non-atomic concurrent views: `receiveSsrcs` and the primary sets are `CopyOnWriteArraySet`; the per-media-type map is a `ConcurrentHashMap`. Upstream documents that the views may be momentarily inconsistent and accepts it to avoid one global lock (ReceiveSsrcStore.kt:28-54).
2. `addReceiveSsrc(ssrc, mediaType)` inserts into the media-type set and `receiveSsrcs`. When the association store says the SSRC is primary, it also inserts into `primaryMediaSsrcs`, and into `primaryVideoSsrcs` when the media type is VIDEO (ReceiveSsrcStore.kt:60-69).
3. `removeReceiveSsrc` removes the SSRC from every set, but leaves empty media-type map entries in place (ReceiveSsrcStore.kt:71-76).
4. When an association arrives later than the SSRC signaling, the handler removes the secondary SSRC from both primary sets (ReceiveSsrcStore.kt:81-86).
5. `debugState` renders the per-media-type sets, primary media SSRCs, and primary video SSRCs as JSON (ReceiveSsrcStore.kt:88-96).
6. The media-type map uses `getOrPut` on a `ConcurrentHashMap`, which is not atomic; concurrent first-inserts for the same media type can lose a set (ReceiveSsrcStore.kt:61). unverified: whether any current caller path can hit this race.

## Rust design

One struct per endpoint, owned by the endpoint's `StreamInformationStore` (single-task ownership per R-mx-006 makes facts 1 and 6 moot): `HashMap<MediaType, HashSet<u32>>`, plus `receive_ssrcs`, `primary_media`, `primary_video: HashSet<u32>`. SSRCs are `u32`. The late-association fixup (fact 4) becomes a direct call from `add_ssrc_association` on the store instead of a callback, because the owning code is the same task. Keep behavior identical: late secondaries are removed from the primary sets only; already-recorded per-media membership is not undone (facts 3, 4). `debugState` becomes a `serde_json::Value` builder behind the debug-state feature.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1)-(4) zero per packet: updates happen only on signaling (SSRC/source add), reads are set lookups off the packet path. (5) at 10x scale the sets grow with signaled SSRCs only. (6) none applies.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | signaling-time state, not per-packet work (docs/10#5 item 6) |

## Tests and fixtures

Written reason for the empty list: no upstream unit test targets this file. Its behavior is exercised through `StreamInformationStore` consumers; add a Rust unit test at port time covering facts 2, 3, and 4 (add as primary, remove, late-association demotion). No fixtures needed.

## Open questions

- No consumer of `primaryVideoSsrcs` outside `debugState` was found by grep; the jvb layer may read it through the interface. Resolve by grepping the jvb records when they exist. Currently unverified.
