---
id: jigasi:src/main/java/org/jitsi/jigasi/SsrcRewriter.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/SsrcRewriter.java
lang: java
loc: 99
kind: source
priority: 1
target: sip
subsystem: sip.media
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTP, RTCP]
rust_crates: [bytes]
perf_items: 1
tests_to_port: []
fixtures_needed: ["rtp/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipCallTransformer.java]]"
---
## Purpose

A per-stream transform engine that rewrites every outgoing RTP packet's SSRC, and every outgoing RTCP packet's sender SSRC, to one fixed value (SsrcRewriter.java:52-57, 92-97). It exists so the SIP leg and the XMPP/JVB leg can share one outgoing SSRC in translator mode.

## In the system

`SipGatewaySession.addSsrcRewriter` installs it on the audio `MediaStream` as an external transformer with `stream.getLocalSourceID()` as the target SSRC (SipGatewaySession.java:1037-1055). This happens only when the account sets `USE_TRANSLATOR_IN_CONFERENCE`; when the stream does not exist yet, a `CallPeerAdapter` retries at `CONNECTED` (SipGatewaySession.java:515-536). It stacks next to `SipCallTransformer` in the same external-transformer slot.

## Behavior notes

1. RTP: any packet of length >= 12 gets `setSSRC(target)`; the predicate is `RTPPacketPredicate`, so RTCP never reaches this path (SsrcRewriter.java:40-57).
2. RTCP: the nested `RTCPTransformer` writes the target SSRC at byte offset 4 (the first sender SSRC field) for packets of length >= 8 (SsrcRewriter.java:92-97). Compound packets keep their later report blocks untouched, so only the first SSRC is rewritten.
3. Sequence numbers, timestamps, and payload bytes are untouched; the rewrite is a 4-byte in-place store, no allocation, no copy (54-56, 94-96).
4. The target SSRC is captured at construction from the stream's local source ID (SipGatewaySession.java:1049); an ICE restart or port change that rebinds the stream needs a new rewriter. Re-adding on `peerStateChanged CONNECTED` covers the late-stream case (SipGatewaySession.java:522-534).

## Rust design

A pure function in `crates/sip/src/media`, not an object: `fn rewrite_rtp_ssrc(pkt: &mut [u8], ssrc: u32)` plus the RTCP variant. The Rust media pipeline applies rewriters as an ordered slice of transforms per stream, so both this and `SipCallTransformer` become transform items, matching the upstream `TransformEngine` slot (docs/09#3.2: pass data through small pipeline stages, not callback objects). Keep the length guards (facts 1-2); they protect garbage from a malformed first packet. Wire behavior is identical by construction: same offsets, same guards.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| In-place 4-byte store on the borrowed buffer, no `Vec` copy per packet | Zero allocations and zero copies per packet, already true in bytes, kept in Rust | low | Checklist item 1-2: upstream already does one in-place write per packet (facts 1-2); the port must not add a copy by converting to owned buffers |

Checklist (docs/10#5): 1. allocations: zero (in-place write). 2. copies: zero. 3. locks: none. 4. syscalls: none; the socket write happens in the stream layer. 5. at 10x: cost scales linearly at 4 bytes per packet; nothing breaks. 6. technique: bytes-slice pipeline stage (docs/09#3.2).

## Tests and fixtures

No upstream unit test. Port-level tests: rewrite an RTP packet and a compound RTCP SR, assert exact byte diffs, and assert the length guards drop nothing (facts 1-2). Fixture: one `rtp/` audio packet capture with a known SSRC pair; reuse the `rtp/` fixture set from the bridge records.

## Open questions

1. Whether the translator mode ever carries video for jigasi is `unverified` (this rewriter is installed on the audio stream only, SipGatewaySession.java:1048-1049; the account flag semantics live in sip-communicator). Resolve from the `crates/sip` media design before M7. blocked: port design decision (record the choice at implementation time)

## 