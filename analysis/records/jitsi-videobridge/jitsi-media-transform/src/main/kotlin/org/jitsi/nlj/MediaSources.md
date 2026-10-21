---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSources.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSources.kt
lang: kt
loc: 75
kind: source
priority: 0
target: bridge
subsystem: media.allocation
status: done
decision: port
risk: low
requirements: [R-mx-004]
touchpoints: []
rust_crates: []
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/MediaSourcesTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Event.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RtpDescriptionPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SourceGroupPacketExtension.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSet.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/SsrcGroup.kt]]"
---

## Purpose

Holds one transceiver's array of `MediaSourceDesc`. Its one job is merge-on-update: when new source descriptions arrive from signaling, keep the old `MediaSourceDesc` instances whose primary SSRC still matches, so their measured bitrate statistics survive re-signaling. The class comment says it should be obsolete once the statistics move out of the descriptors (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSources.kt:22-28).

## In the system

Owned by `Transceiver` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:241-252). `Transceiver.setMediaSources` calls `setMediaSources` (merge), reads back the merged array, clones the signaled array, and forwards both in a `SetMediaSourcesEvent` to the receiver pipeline (Transceiver.kt:243-246). Producers of the initial arrays live in jvb (`MediaSourceFactory`, Endpoint, Relay); they are out of this record's scope. The upstream comment records the trade-off that motivated the merge: values measured on the bridge are trusted over values from signaling (MediaSources.kt:47-51).

## Behavior notes

1. `setMediaSources(newSources)`: if either side is empty, replace wholesale and report changed iff sizes differ (MediaSources.kt:34-38).
2. Otherwise build a merged array positionally from the new list: for each new source, if an old source matches its `primarySSRC`, keep the old instance (statistics preserved, encodings from signaling deliberately discarded); else take the new instance (MediaSources.kt:40-56).
3. Return value means "the visible source set changed": true iff the count changed or not every old source was matched (MediaSources.kt:58). `Transceiver.setMediaSources` returns it to its caller (Transceiver.kt:243).
4. `getMediaSources()` returns the live array by reference, not a copy (MediaSources.kt:61).
5. `debugState()` emits a Jackson object tree keyed by source name with owner, video type, and per-encoding stats (MediaSources.kt:63-74).

## Rust design

One `struct MediaSources { sources: Vec<MediaSourceDesc> }` owned by the transceiver's receive-side state. Port `set_media_sources` as the same two-phase merge, returning a `bool` with identical semantics (facts 1-3). The deliberate-keep-old rule must survive: re-signaled encodings do not overwrite measured layer statistics. `get_media_sources` returns `&[MediaSourceDesc]` or an `Arc<[MediaSourceDesc]>` snapshot; the Rust borrow checker then enforces what upstream only documents (fact 4's aliasing). `debug_state` becomes a `tracing`-friendly serde struct, serialized only when debug state is requested. This is the merge seam described for allocation data in docs/07-rust-port-architecture.md#4 (conference actor owns allocation state; signaling updates flow to it).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) one `Array` allocation per signaling update — per-conference-frequency, not per packet; acceptable. (2) No data copies. (3) No locks; single-threaded by convention. (4) No syscalls. (5) At 10x scale, merge cost is O(new x old) per re-signaling event; bounded by source count. Section 2-4 techniques: none applies to the merge itself; only the snapshot discipline from the [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]] record touches this class.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Swap in an `Arc<[MediaSourceDesc]>` on each update instead of exposing the live array | Removes cross-thread aliasing of the source array between transceiver, event consumers, and allocation snapshots | low | docs/10#5 item 3: shared mutable arrays are a lock waiting to happen; snapshots are immutable by construction |

## Tests and fixtures

Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/MediaSourcesTest.kt`: it covers the empty-side replacement, instance preservation on match, and the changed-flag semantics. Pure logic; no fixtures.

## Open questions

- none
