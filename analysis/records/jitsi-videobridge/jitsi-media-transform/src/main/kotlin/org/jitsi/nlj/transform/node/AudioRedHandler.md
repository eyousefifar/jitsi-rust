---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/AudioRedHandler.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/AudioRedHandler.kt
lang: kt
loc: 356
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: high
requirements: [R-mx-002, R-mx-006]
touchpoints: [RTP]
rust_crates: [bytes]
perf_items: 3
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/AudioRedHandlerTest.kt", "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/PerSsrcMapCapTest.kt"]
fixtures_needed: ["rtp/audio-red/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/AudioRtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RedAudioRtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketCache.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RedPacketParser.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/AudioLevelHeaderExtension.kt]]"
---
## Purpose

Applies or removes Opus RED (RFC 2198-style audio redundancy, docs/02-media-plane.md#3.4) per SSRC on the send path. For plain audio it can encapsulate the packet plus up to two earlier packets as redundancy. For incoming RED it can strip the wrapper and synthesize the redundancy blocks the next hop did not receive. It never decodes audio (R-mx-002): all work is RTP header and payload-block splicing.

## In the system

Constructed exactly once, as the second stage of `RtpSenderImpl.outgoingRtpRoot`, right after the RTP pre-processor (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:170-173). It is a `MultipleOutputTransformerNode`: one input packet can leave as a list (recovered redundancy packets) (AudioRedHandler.kt:41-44; see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]). Its `streamInformationStore` is the transceiver-wide store shared by sender and receiver (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:87-89, 114-121), so `redPayloadType` is set only when the endpoint signaled an `AudioRedPayloadType` (the `http://jitsi.org/opus-red` SDP form, docs/04-protocol-reference.md:125). The RED wire format itself lives in [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RedAudioRtpPacket.kt]].

## Behavior notes

1. Node-level state: `audioLevelExtId` and `redPayloadType`, both nullable and refreshed by store callbacks — payload-type changes and the `SSRC_AUDIO_LEVEL` extension mapping (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/AudioRedHandler.kt:49-69).
2. Per-SSRC handlers live in an LRU map capped at `MAX_SSRCS = 1024`; eviction stops the handler, which flushes its cache and returns buffers (AudioRedHandler.kt:52-60, 299-304).
3. `transform` passes non-audio packets through untouched, picks the per-SSRC handler, and dispatches: `RedAudioRtpPacket` to `transformRed`, everything else to `transformAudio` (AudioRedHandler.kt:71-80).
4. Each SSRC holds `sentAudioCache = RtpPacketCache(20, synchronize = true)`: 20 slots keyed by sequence number, inserts clone the packet and the cache owns the clones (buffer return duty), peek does not clone (AudioRedHandler.kt:118-124; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketCache.kt:119-133).
5. `transformAudio`: if `redPayloadType` is null or policy is `NOOP`/`STRIP`, forward unchanged. Otherwise insert into the cache, then select redundancy by `distance`: ONE protects seq-1 (VAD-filtered). TWO first takes seq-1 with no VAD check, and adds seq-2 (VAD-filtered) only if seq-1 was found; if seq-2 is absent, seq-1 is still added unless `vadOnly` rejects it (AudioRedHandler.kt:130-201).
6. The distance-2 rule is a wire-compatibility invariant, not an optimization: redundancy sequence numbers must directly precede the primary, because another jitsi-videobridge (Octo) assumes it (AudioRedHandler.kt:168-173).
7. A cached packet is eligible as redundancy only when its timestamp diff from the primary is at most `MAX_TIMESTAMP_OFFSET = 0x3fff`; this drops 400 ms Opus frames under DTX from redundancy (AudioRedHandler.kt:204-221; jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RedPacketParser.kt:204).
8. VAD check reads the ssrc-audio-level extension (RFC 6464) via the mapped ext id; no mapping means no VAD (AudioRedHandler.kt:223-225).
9. Encapsulation builds a new `RedAudioRtpPacket` from primary plus redundancy list, swaps it into the `PacketInfo`, and returns the primary's original buffer to the pool; redundancy buffers are only peeked, never returned (AudioRedHandler.kt:193-201).
10. `transformRed`: strip when `redPayloadType` is null (receiver cannot do RED) or policy is `STRIP`; with `NOOP`/`PROTECT_ALL` forward as-is (AudioRedHandler.kt:234-247).
11. Stripping path: if seq-1 or seq-2 is missing from the cache, decapsulate and, for each redundancy block whose sequence equals a missing one, emit a new `PacketInfo` with `packetOrigin = Synthesized` and insert it into the cache; a redundant block that was already received is inserted but not re-emitted. If neither is missing, only `removeRed()` runs (AudioRedHandler.kt:247-291).
12. A malformed RED payload raises `IllegalArgumentException` from the parser; the handler logs a warning with the endpoint id and first 50 bytes and drops the packet — counted as `invalidRedPacketsDropped` (AudioRedHandler.kt:273-280).
13. The primary is forwarded only if its sequence is not already in the cache — it may already have been synthesized from an earlier RED packet (AudioRedHandler.kt:283-290).
14. `stop` stops every per-SSRC handler (flush = return cached buffers) and clears the map; node stats carry the config plus seven counters (AudioRedHandler.kt:84-113, 334-350).
15. Config: `jmt.audio.red.policy` (`NOOP`|`STRIP`|`PROTECT_ALL`), `jmt.audio.red.distance` (`ONE`|`TWO`), `jmt.audio.red.vad-only` (bool). `PROTECT_DOMINANT` is a commented-out TODO (AudioRedHandler.kt:299-356).

## Rust design

`AudioRedHandler` stays one stage on the endpoint task's send stage list, owning `HashMap<Ssrc, SsrcRedHandler>` with the same 1024 LRU cap and eviction-flush (R-mx-006: the endpoint task is the only accessor, so the map needs no lock; eviction order = insertion/access order as upstream). Faithful port per docs/07 section 3.3, because the encapsulation rules are wire-visible.

- `SsrcRedHandler { cache: SeqCache }` where `SeqCache` is a 20-slot ring keyed by 16-bit sequence number resolved through the same index-tracker logic as `RtpPacketCache` (port once in the util module; see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketCache.kt]]). Each slot owns one pooled buffer clone; `Drop` returns it to the pool.
- Encapsulation (facts 5-9): build the RED packet into one pooled output buffer (primary payload plus up to two redundancy block headers and payloads, per the RedPacketParser layout); the ONE/TWO/vadOnly selection logic ports line-for-line, including the Octo ordering rule (fact 6) and the `0x3fff` timestamp gate (fact 7). The upstream "return primary buffer, keep peeked redundancy" ownership maps to borrowing the cached slots while writing the output buffer, then returning the primary's buffer to the pool.
- Decapsulation (facts 10-13): split the RED payload in place where possible; each recovered block becomes its own `PacketInfo` with `origin: PacketOrigin::Synthesized` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]). A parse failure of the block headers is a typed `RedParseError` handled as drop-plus-warn, not an exception.
- Store callbacks become the endpoint task's config messages: payload-type updates and extension-id updates arrive as events and rewrite the two fields before further packets drain.
- Config loads at start (docs/07#4 item 6) into a `RedConfig { policy, distance, vad_only }`.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) upstream allocates per encapsulated packet: one cloned cache insert plus one new `RedAudioRtpPacket` buffer (facts 4, 9), and per stripped RED packet one `PacketInfo` plus packet clones per recovered block; the pooled design keeps allocation to at most one output buffer and zero for pass-through. (2) Upstream copies the primary payload into the new RED packet and clones on every cache insert; the ring of pooled buffers makes insert a move and keeps the one unavoidable copy (primary plus redundancy must be contiguous on the wire, RFC 2198). (3) Upstream takes the `RtpPacketCache` monitor per insert/peek because `stop` may race another thread (AudioRedHandler.kt:122-123); single-task ownership removes it. (4) No syscalls. (5) At 10x: the per-SSRC map is bounded (1024) and per-SSRC memory is 20 slots; audio packet rates are low, so the first wall is nothing in this class. (6) S1 and S3 apply; S4 partially (contiguity forces one copy).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Fixed 20-slot ring of pooled buffers per SSRC, inserts move ownership | Removes one packet clone per sent audio packet | medium: cache slots must return buffers on evict/stop exactly once | docs/10#2 S1: the cache size is a constant (fact 4); heap churn per audio packet is pure waste |
| Drop the `synchronize = true` monitor; endpoint task owns the handler | Removes 2-3 lock acquisitions per audio packet | low | docs/10#2 S3: only `stop` raced upstream; teardown now happens before task drop on the same task |
| Emit recovered blocks as `SmallVec<[PacketInfo; 3]>` from the stage | Removes heap list allocation per decapsulated RED packet | low | docs/10#2 S1: the maximum fan-out is primary plus two blocks (fact 11), a bound known statically |

## Tests and fixtures

Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/AudioRedHandlerTest.kt` wholesale: it drives Opus and RED packet streams through the handler and asserts the expected RED and Opus output streams, including recovery (`shouldBeTheExpectedRedStream`/`shouldBeTheExpectedOpusStream`, AudioRedHandlerTest.kt:196-257). It needs `AudioRedPayloadType` registration and ssrc-audio-level extension mapping, so the Rust port of the stream-information store callbacks must exist first. Fixtures: a short Opus stream plus its RED form under `rtp/audio-red/` (docs/08 section 8 format). `risk: high` is justified by the wire-visible encapsulation rules; these tests and fixtures are the gate.

## Open questions

1. Whether the sender's store view can observe a RED payload type that the *remote receiver* did not signal (the store is shared transceiver-wide, fact in system). Upstream intent is clear (strip when unsupported). resolved: there is no second list to diverge — one per-transceiver `StreamInformation` store feeds both directions (see analysis/records/jitsi-videobridge/jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.md, corpus complete), and its payload types are built from the endpoint's signaled descriptions by `PayloadTypeUtil`, which maps RED to `AudioRedPayloadType` for audio (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/util/PayloadTypeUtil.kt:111-116); the sender therefore observes exactly the receive-side signaled set, which is what the strip check should consult (AudioRedHandler.kt:64).
2. Default values of `jmt.audio.red.policy`/`distance`/`vad-only` from `reference.conf`. resolved: `policy = NOOP`, `distance = TWO`, `vad-only = true` (jitsi-videobridge:jitsi-media-transform/src/main/resources/reference.conf:135, 141, 144).
