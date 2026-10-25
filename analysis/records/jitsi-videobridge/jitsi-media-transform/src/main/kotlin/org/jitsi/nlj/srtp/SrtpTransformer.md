---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpTransformer.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpTransformer.kt
lang: kt
loc: 296
kind: source
priority: 0
target: bridge
subsystem: media.transport
status: done
decision: adapt
risk: high
requirements: [R-mx-001, R-mx-006, R-ar-010]
touchpoints: [SRTP, RTP, RTCP]
rust_crates: [str0m, ring, bytes]
perf_items: 3
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/EndToEndHarness.kt", "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsTest.kt"]
fixtures_needed: ["rtp/", "dtls/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpUtil.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpConfig.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/SrtpTransformerNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/UnparsedPacket.kt]]"
---
## Purpose

The four per-packet SRTP transformers (RTP/SRTCP encrypt/decrypt) built on jitsi-srtp crypto contexts. The abstract base owns one crypto context per SSRC in a bounded LRU and runs the transform outside the map lock; the concrete classes add the RTP versus RTCP header handling and the decrypt-side optimizations (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpTransformer.kt:34-296). `SrtpTransformers` bundles the four for one session (SrtpTransformer.kt:284-296).

## In the system

`SrtpUtil.initializeTransformer` constructs the bundle; `Transceiver.setSrtpInformation` installs it into both pipelines (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:296-325). `RtpReceiverImpl` puts the decrypt transformers into `SrtpDecryptNode` and `SrtcpDecryptNode` in the incoming tree, RTP after the discard marking nodes, SRTCP first in its own path (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:113-114, 227, 267, 303-305). `RtpSenderImpl` installs the encrypt pair (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:270-272). [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/SrtpTransformerNode.kt]] wraps them: it caches up to 1024 packets before the transformer is set, drops non-OK packets, and counts per-status failures. `shouldDiscard` and `resetPayloadVerification` come from [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]].

## Behavior notes

Context cache (the abstract base):

1. Contexts live in an access-ordered `LRUCache` capped at `MAX_SSRCS = 1024`, keyed by SSRC, guarded by synchronizing on the map. Eviction drops the context; its native resources are freed by a Java cleaner. Eviction resets ROC and replay state for that SSRC, so the cap must exceed any active SSRC count (SrtpTransformer.kt:43-50, 131-134).
2. The lock covers lookup and derivation only; the transform itself runs unlocked (SrtpTransformer.kt:99-115).
3. `cacheContextOnlyOnSuccessfulTransform` is false by default. Decrypt transformers set it true: a derived context is cached only after the first packet authenticates, so SSRCs that never succeed do not fill the LRU (SrtpTransformer.kt:64-69, 110-122).
4. `deriveContext` failure logs and returns `SrtpErrorStatus.FAIL` without caching (SrtpTransformer.kt:105-108).
5. RTP transformers require the packet to already be parsed as `RtpPacket`; the key is (SSRC, sequence number) from the parsed header, and contexts are derived with index 0 (SrtpTransformer.kt:145-154).
6. RTCP transformers never see a parsed RTCP packet before decryption, so they read the sender SSRC straight from the buffer with `RtcpHeader.getSenderSsrc` (SrtpTransformer.kt:168-174).

Decrypt transformers:

7. `SrtcpDecryptTransformer.reverseTransformPacket` also calls `packetInfo.resetPayloadVerification()`; the payload changed, so old verification strings are stale (SrtpTransformer.kt:186-194).
8. `SrtpDecryptTransformer` early-discard bypass: when `packetInfo.shouldDiscard` is set, and the context is not new, and `alwaysProcess` is false (config greater than 0), and the counter of consecutive early-discards has not exceeded `maxConsecutivePacketsDiscardedEarly`, the SRTP stack is skipped and `OK` is returned. Skipping forever would break the ROC, so the bound exists (SrtpTransformer.kt:230-252; config default `-1` disables bypass, jitsi-videobridge:jitsi-media-transform/src/main/resources/reference.conf:101-105).
9. A new context is never bypassed: it must authenticate one real packet before it is cached, so the returned status is trustworthy (SrtpTransformer.kt:239-247).
10. Any successful transform resets the early-discard counter (SrtpTransformer.kt:257-263).
11. `doTransform` passes `packetInfo.shouldDiscard` into `reverseTransformPacket`, which lets the library update the ROC for a bypassed-later packet without authenticating its payload (SrtpTransformer.kt:257-258).

Encrypt transformers:

12. `SrtpEncryptTransformer.transformPacket` encrypts, converts the packet to `UnparsedPacket` so later nodes cannot parse ciphertext, and resets payload verification (SrtpTransformer.kt:269-278).
13. `SrtcpEncryptTransformer` does the same for RTCP (SrtpTransformer.kt:201-219).

14. `SrtpTransformers.close()` closes all four; the transceiver closes them on stop only when it created them internally (SrtpTransformer.kt:284-296; Transceiver.kt:369-376).

## Rust design

Adapt onto str0m's SRTP stack inside `bridge::transport` (docs/07 section 3.1, R-ar-010). Keep the shape: a `SrtpTransformer` struct per direction with a `HashMap<u32, SrtpContext>` behind the endpoint's ownership, replacing facts 1 to 4:

- One transformer per (endpoint, direction) owned by the endpoint task. Per-endpoint ordered processing (R-mx-006) removes the synchronized map: lookups are plain `HashMap` on the task thread, eviction is a bounded map with the same 1024 cap and the same "evicted context loses ROC state" caveat documented.
- Fact 3 becomes: insert the context only after the first successful auth (a two-state entry or re-derive on miss, matching upstream semantics).
- Facts 5 and 6 keep their exact keying: RTP key = SSRC from the parsed header (index 0), RTCP key = sender SSRC read from the raw buffer.
- Fact 8 to 11 are upstream-specific optimizations over a jitsi-srtp ROC behavior. Port the `shouldDiscard` bypass only if str0m's decrypt path allows ROC update without authentication; otherwise decrypt normally and drop after. The observable contract is R-mx-001: duplicates accepted, ROC correct, discarded packets never forwarded. `max_consecutive_packets_discarded_early` stays in config with default `-1`.
- Fact 12 to 13: keep the encrypted-packet-as-opaque rule. In Rust this is a type-state change (`PlainPacket` / `EncryptedPacket`) on the pipeline enum, so parsing ciphertext is a compile error rather than a landmine.

Errors: `SrtpErrorStatus` maps to a Rust enum (`Ok`, `Fail`, `AuthFail`, `ReplayFail`, `ReplayOld`, `InvalidPacket`, matching the six counted in SrtpTransformerNode.kt:113-122); the node drops and counts, unchanged.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per packet: upstream allocates nothing per packet in this file (the LRU holds contexts, not packets); `transform` reuses the packet buffer in place. The Rust port keeps zero.
2. Copies: decrypt/encrypt operate in place on the pool buffer (facts 7, 12); keep `bytes::BytesMut` in-place semantics (S4).
3. Locks per item: one synchronized map access per packet (fact 2, SrtpTransformer.kt:99-115). The port removes it via endpoint ownership.
4. Syscalls: none here.
5. At 10x scale: 1024 SSRCs per transformer is the breaking point (fact 1); relay endpoints with many SSRCs need the cap re-measured.
6. Techniques: S3 (no locks on the hot path) and S5 (hardware AES) apply; S4 applies to the in-place transform.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Per-endpoint HashMap without synchronization (replaces fact 2 lock) | Removes one lock acquire per packet on the hottest path | low | Endpoint tasks already serialize access (R-mx-006); the lock defends against nothing (docs/10#2 S3) |
| ring/str0m AES-NI contexts (fact 1 factory choice disappears) | SRTP is the top CPU consumer at scale; AEAD preferred | medium | SHA1 profiles must stay for compat (docs/10#2 S5) |
| Type-state plain/encrypted packets (facts 12-13) | Prevents reparse of ciphertext; removes the `toOtherType` allocation | low | Upstream mutates a wrapper and warns it is a landmine (SrtpTransformer.kt:211-217) |

## Tests and fixtures

No upstream unit test targets this file directly; the transformers are exercised by `EndToEndHarness` (full pipeline with real DTLS+SRTP) and `DtlsTest`. Port both. Fixtures: `rtp/` holding SRTP packets per profile (including a duplicate sequence number for R-mx-001 and a `shouldDiscard` burst for facts 8 to 11) and `dtls/` for the keying material. Risk: high makes these fixtures the review gate.

## Open questions

1. Whether str0m's SRTP accepts a duplicate receive index (R-mx-001) and supports cryptex; same as [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpUtil.kt]] question 1. resolved: str0m never re-decrypts a duplicate — the session drops dupes before SRTP unprotect via `stream.is_new_packet` (reference/str0m/src/session.rs:655-663), and cryptex is absent from reference/str0m (grep), so duplicate-acceptance for R-mx-001 and encrypted extensions both need the custom transformer path (see the SrtpUtil record, item 1).
2. Whether the 1024-SSRC cap is ever hit on relay transceivers (many remote endpoints share one relay transceiver). See the Relay record. resolved: see analysis/records/jitsi-videobridge/jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.md (corpus complete) — relayed endpoints are added per relay with an SSRC index build and no in-tree bound on their count (Relay.md fact 14, Relay.kt:717-795), so reaching 1024 SSRCs on one relay transceiver requires >1024 distinct media SSRCs from one relay; whether any production relay hits that is a deployment measurement, and the cap's own behavior lives in jitsi-srtp (not cloned).
