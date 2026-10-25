---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/xmpp/MediaSourceFactory.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/xmpp/MediaSourceFactory.java
lang: java
loc: 840
kind: source
priority: 1
target: bridge
subsystem: control.signaling
status: done
decision: port
risk: high
requirements: [R-fc-005, R-mx-002]
touchpoints: ["source@jingle:groups", "source-group@jingle:groups", "ssrc-info@jitsi:meet"]
rust_crates: []
perf_items: 1
tests_to_port:
  - "jvb/src/test/java/org/jitsi/videobridge/xmpp/MediaSourceFactoryTest.java"
  - "jvb/src/test/kotlin/org/jitsi/videobridge/MediaSourceFactoryTest.kt"
fixtures_needed: ["jingle/source-simulcast-rtx.xml"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/VideoType.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SourceGroupPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/MediaSource.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
---
## Purpose

Builds `MediaSourceDesc` trees (nlj) from jingle `source`/`source-group` XML. It groups SSRCs into video sources via the SIMULCAST/FID/FEC-FR group semantics, attaches RTX secondary SSRCs, assigns owner and name, and constructs the per-encoding spatial/temporal layer descriptions (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/xmpp/MediaSourceFactory.java:39-53, 511-568).

## In the system

Static utility class, no instances. The colibri2 handler is the only main-tree caller: `MediaSourceFactory.createMediaSource(it.sources, it.ssrcGroups, c2endpoint.id, it.id, it.isSynthetic)` builds each endpoint's `mediaSources` from a `conference-modify`, and the same call parses relay source descs (colibri2/Colibri2ConferenceHandler.kt:300, 544). The deprecated `createMediaSources(sources, groups)` two-arg form remains for the legacy path and tests (MediaSourceFactory.java:524-568). Output type lives in nlj: `MediaSourceDesc` with `rtpEncodings`, `owner`, `sourceName`, `synthetic` (jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt:37-60). `SourcePacketExtension`/`SourceGroupPacketExtension` and the colibri2 `MediaSource` wrapper come from jitsi-xmpp-extensions; their records are the wire-side counterparts.

## Behavior notes

1. Layer model is fixed: one spatial layer per stream (`numSpatialLayersPerStream = 1`) and three temporal layers per stream, over-estimated on purpose because temporal layer count is not signaled; a correct count avoids dropping unrecognized layers (MediaSourceFactory.java:608-620, and the same comment at 540-550).
2. `createRTPLayerDescs` builds `spatialLen * temporalLen` `VpxRtpLayerDesc`s with dependency arrays: a layer depends on (s-1,t), (s,t-1), or both; base layers get the shared empty array. Frame rate starts at 30/2^(temporalLen-1) and doubles per temporal layer. `temporalId`/`spatialId` are -1 when only one layer of that kind exists (MediaSourceFactory.java:85-146).
3. Heights: base 180 px (`VP8_SIMULCAST_BASE_LAYER_HEIGHT`, "hardcoded ugh"), doubled per additional primary SSRC/encoding (MediaSourceFactory.java:53, 803-815). Upstream marks this "only correct if the highest res is 720p" (MediaSourceFactory.java:803).
4. Group parsing order matters: SIMULCAST groups first, then FID, then FEC-FR; for SIMULCAST every SSRC is primary, for others only the group's first SSRC (MediaSourceFactory.java:344-380).
5. `removeReferences` deletes groups containing any of the source's SSRCs and removes those groups' SSRCs from the remaining source list, so an RTX SSRC grouped with a primary never becomes its own source (MediaSourceFactory.java:272-303, worked example at 287-297).
6. Empty group with sources list empty/missing is the "clear all groups" signal; it is skipped, with a warning when other groups coexist (MediaSourceFactory.java:352-365). A source with ssrc -1 is the "clear all sources" signal and is likewise skipped (MediaSourceFactory.java:401-420).
7. Leftover unprocessed groups log a warning with their XML; the sources still parse (MediaSourceFactory.java:391-399).
8. Owner extraction: the `ssrc-info` extension's `owner` attribute; only the JID resource part is kept, since it equals the colibri endpoint id. The attribute path avoids building JID part objects (MediaSourceFactory.java:457-509). Owner/name default from `SourceSsrcs` fields set off the source's first SSRC (MediaSourceFactory.java:436-455).
9. The colibri2 entry `createMediaSource` requires non-null owner and name, returns null when `sources` is null or no sources resolve, and warns when the resolved source count is not 1 (MediaSourceFactory.java:580-638).
10. `createSource` throws `IllegalArgumentException("The 'name' is missing...")` when the name is null; owner likewise (MediaSourceFactory.java:817-824). The Kotlin test pins the name message (jvb/src/test/kotlin/org/jitsi/videobridge/MediaSourceFactoryTest.kt:27-34).
11. Secondary SSRC types: only `FID` maps (to RTX); other semantics log an error and drop that secondary SSRC (MediaSourceFactory.java:62-73, 169-189). The map is built lazily behind a synchronized static (MediaSourceFactory.java:60-73).
12. `getVideoType` reads the first source's `videoType` attribute (uppercase-matched) and defaults to `CAMERA` (MediaSourceFactory.java:829-839; nlj VideoType enum).
13. FEC-FR groups are recognized in grouping (fact 4) but `getSecondarySsrcs` includes them as secondary entries with their semantics string; only FID survives the type map into `addSecondarySsrc` (MediaSourceFactory.java:202-225, 169-189).

## Rust design

A pure function module in `crates/protocol` or `crates/bridge::signaling`: `fn create_media_source(sources: &[Source], groups: &[SourceGroup], owner: &str, name: &str, synthetic: bool) -> Option<MediaSourceDesc>`, where `Source`/`SourceGroup` are the protocol-crate decoded forms (R-fc-005). No async, no I/O.

- Replace the mutable copy-list algorithm (fact 5) with a worklist over group indices in the fixed order SIM, FID, FEC-FR, marking consumed SSRCs in a `HashSet<u32>`; the observable result (which SSRCs group into which source) is identical and the port avoids `removeIf` surprises.
- Represent `SourceSsrcs` as `struct SourceSsrcs { ssrcs: SmallVec<[u32; 4]>, owner: Option<String>, name: Option<String> }`. Replace the -1 sentinel (fact 6) with `Option<u32>` at the protocol-decode boundary.
- Layer construction mirrors facts 1-3: keep the constant 1x3 layer shape and the 180-px base height. Keep heights only as advisory values on `RtpLayerDesc` (they feed allocation, not wire format).
- Errors: missing name/owner become a typed error (`MissingName`, `MissingOwner`), not a panic, but keep the upstream throw sites as the port's error sites (fact 10). The `size != 1` case stays a warning plus best-effort first-source pick (fact 9).
- The synchronized lazy map (fact 11) becomes a const lookup on `Semantics`; unknown semantics drop the secondary SSRC with a `tracing` warning, same observable behavior.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): signaling-time code, once per source update, not per packet. 1. Allocations: upstream allocates dozens of small objects per call (maps, lists, streams); the port can do one arena pass. 2. Copies: list copies in `getSourceSsrcs` (MediaSourceFactory.java:340-342) are removable with index-based marking. 3. Locks: the static synchronized map (fact 11) disappears. 4. Syscalls: none. 5. At 10x: source updates scale with endpoints times media types; a storm of re-signals is bounded by colibri2 ordering. 6. S1/S3 do not apply (no packets); this is parse-once data.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Single-pass grouping with a consumed-SSRC set (no list copies, no streams) | Fewer allocations per source update; simpler to reason about | low | Checklist items 1-2: the copy-list algorithm allocates O(groups * sources) wrappers per update; behavior-neutral by construction (facts 4-5) |

## Tests and fixtures

Port both tests: `jvb/src/test/java/org/jitsi/videobridge/xmpp/MediaSourceFactoryTest.java` (301 loc: single stream, rtx pairing, empty SIM group, empty source, source-name cases at lines 205-301 and more above) and `jvb/src/test/kotlin/org/jitsi/videobridge/MediaSourceFactoryTest.kt` (missing-name throw). Required fixture: `jingle/source-simulcast-rtx.xml` - a real colibri2 `Media` block with 3 SIM SSRCs plus RTX groups, to pin XML-to-desc parity end to end. risk: high because wrong grouping silently drops or mis-projects video; the fixture plus ported tests are the gate.

## Open questions

1. Whether heights (180/360/720) matter to the Rust allocation code or only `RtpLayerDesc` indices. resolved: heights matter — allocation filters and orders by them: constraint capping `layer.height <= constraints.maxHeight` and min-height selection (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/SingleSourceAllocation.kt:298-319), plus debug strings (BandwidthAllocation.kt:101-103, Layers.kt:48), so `RtpLayerDesc` must keep a real height field, not just indices; see analysis/records/jitsi-videobridge/jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocator.md (corpus complete).
2. FEC-FR secondary SSRCs never attach (only FID maps, fact 11). resolved: confirmed — `SsrcAssociationType.FEC` associations are parsed and stored (Colibri2ConferenceHandler.kt:388) but the only functional consumer of secondary SSRCs is RTX (`RetransmissionSender.kt:71`, `SsrcCache.kt:69`); FEC appears only in debug-state JSON (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpEncodingDesc.kt:172-173), so no tree path attaches or uses FEC-FR mappings.
