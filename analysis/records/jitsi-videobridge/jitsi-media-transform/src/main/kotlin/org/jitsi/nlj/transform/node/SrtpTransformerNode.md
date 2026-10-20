---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/SrtpTransformerNode.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/SrtpTransformerNode.kt
lang: kt
kind: source
loc: 174
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-001, R-mx-006]
touchpoints: [SRTP]
rust_crates: [bytes, str0m]
perf_items: 2
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/SrtpDecryptTest.kt", "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/outgoing/SrtpEncryptTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpTransformer.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/NodeStatsBlock.kt]]"
---

## Purpose

Pipeline wrapper that applies an SRTP/SRTCP transform to every packet, once the crypto transformer exists. Before the transformer arrives (DTLS handshake not finished), it caches up to 1024 packets so the start of the stream, likely a keyframe, is not lost. It also counts SRTP error outcomes for stats.

## In the system

Abstract base with four concrete nodes: `SrtpDecryptNode`, `SrtcpDecryptNode`, `SrtpEncryptNode`, `SrtcpEncryptNode` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/SrtpTransformerNode.kt:160-174). `RtpReceiverImpl` builds the decrypt pair (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:113-114) and places SRTP decrypt after the audio-level pre-decrypt node (RtpReceiverImpl.kt:227) and SRTCP decrypt in the RTCP branch (RtpReceiverImpl.kt:267). `RtpSenderImpl` builds the encrypt pair (RtpSenderImpl.kt:136-137) with SRTP encrypt at RtpSenderImpl.kt:184 and SRTCP encrypt at RtpSenderImpl.kt:229. The `transformer` field is injected after DTLS completes (RtpReceiverImpl.kt:303-305, RtpSenderImpl.kt:271-272). The actual crypto lives in `AbstractSrtpTransformer` (wave-5 srtp records); this file owns only caching, dispatch, and counting.

## Behavior notes

1. Without a transformer, packets are appended to `cachedPackets`; when the cache exceeds 1024 entries the oldest is discarded; `numCachedPackets` counts every packet ever cached, including dropped ones (SrtpTransformerNode.kt:30-34, 62-66, 94-103).
2. Once the transformer is set, a non-empty cache is flushed: the new packet is appended, the whole list is transformed in order, and the cache clears (SrtpTransformerNode.kt:77-81).
3. With an empty cache, a single packet is transformed directly (SrtpTransformerNode.kt:83-91).
4. A transform returning anything but `SrtpErrorStatus.OK` discards that packet; error statuses are counted per kind: fail, auth_fail, replay_fail, replay_old, invalid_packet (SrtpTransformerNode.kt:48-54, 106-122). Note: upstream disables replay checking at the crypto layer (docs/02-media-plane.md:49, R-mx-001), so replay counters stay zero in the bridge.
5. All cache and transform operations run inside `synchronized(cachedPackets)` (SrtpTransformerNode.kt:77, 96).
6. `time_initial_hold_ms` reports how long the first packet waited for the transformer; while waiting, stats report state `hold_for_transformer` (SrtpTransformerNode.kt:59-60, 69-75, 124-131).
7. `stop()` discards any still-cached packets (SrtpTransformerNode.kt:151-157).
8. Stats also expose `transformer?.numCachedContexts` (SrtpTransformerNode.kt:138, 148).

## Rust design

Keep the node as a small struct owned by the endpoint task: `struct SrtpNode { transformer: Option<Arc<dyn SrtpTransformer>>, cache: VecDeque<PacketInfo>, counters }`. The endpoint task is the only accessor (R-mx-006), so both `synchronized` blocks vanish. The transformer arrives as an `Arc` handed over when DTLS keys are exported (str0m exposes keying decisions, docs/07-rust-port-architecture.md#3.1); until then the cache behaves exactly as facts 1-3. The output stays `SmallVec<[PacketInfo; 1]>` to match `MultipleOutputTransformerNode` without a heap allocation in the common case. Error handling maps each `SrtpErrorStatus` to a counter plus a discard; no packet is ever forwarded on error (fact 4). Crypto itself is not designed here; see the srtp records.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): steady-state allocations are zero for the single-packet path; the flush path allocates one list. Copies: none in this file. Locks: two `synchronized` blocks per packet in Kotlin (fact 5); the port removes both via endpoint ownership. Syscalls: none. At 10x scale the bounded 1024-packet cache caps memory per node; nothing breaks first. SRTP CPU cost belongs to S5 (hardware AES via `ring`/`aws-lc`), documented in the srtp records.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Single-owner node, no `synchronized` on the packet path | Removes one lock acquire/release per encrypted or decrypted packet | low | Checklist item 3: per-endpoint ordered processing (R-mx-006) already serializes access; the lock defends against nothing (docs/10#2 S3) |
| Inline single-packet transform, no list boxing | Removes per-packet `listOf`/`mutableListOf` allocation | low | Checklist item 1: allocation count can be zero with a `SmallVec`-style output |

## Tests and fixtures

Port `SrtpDecryptTest.kt` and `SrtpEncryptTest.kt`; they exercise the wrapped transformer end to end against captured DTLS/SRTP samples (decrypt/encrypt correctness, auth-failure handling, context caching; SrtpDecryptTest.kt:38-107). The node-level behavior (pre-key caching, 1024 cap, in-order flush) has no upstream test; the Rust port adds unit tests with a fake transformer that records call order: cache N packets before the transformer is set, then assert the flush order and the oldest-dropped cap.

## Open questions

- The 1024-packet cap has no upstream comment justifying the value. Resolve by measuring how many packets can arrive between first RTP and DTLS completion in the M2 transport harness; keep 1024 unless that shows overflow. Currently unverified.
