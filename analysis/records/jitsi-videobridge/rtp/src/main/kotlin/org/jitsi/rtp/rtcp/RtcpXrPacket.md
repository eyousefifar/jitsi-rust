---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpXrPacket.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpXrPacket.kt
lang: kt
loc: 44
kind: source
priority: 0
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTCP XR]
rust_crates: [bytes]
perf_items: 1
tests_to_port: []
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpHeader.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt]]"
---

## Purpose

Stub for the RTCP extended report (PT 207, RFC 3611 section 2). It only binds the packet type and length to a buffer window so the compound parser can skip XR sub-packets instead of failing. No fields are parsed and no builder exists; upstream labels it explicitly a stub to parse and ignore (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpXrPacket.kt:19-21).

## In the system

`RtcpPacket.parse` constructs it for type 207 (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpPacket.kt:94). `RtcpTermination` matches it, logs nothing beyond the receive counter, and notes the traffic source: Chrome sends XRs during screenshare (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt:82-87). Nothing else consumes it.

## Behavior notes

1. `PT = 207`; the class adds no fields or accessors beyond the `RtcpPacket` header view (RtcpXrPacket.kt:34-44).
2. Length handling is inherited: the compound parser advances by `(lengthField + 1) * 4`, so XR bodies are skipped correctly without interpretation (RtcpPacket.kt:79-82).
3. `clone` copies the buffer (RtcpXrPacket.kt:39).
4. XR report blocks (loss RLE, VOIP metrics, and so on) are unread; any consumer need would require a real implementation (upstream TODO, RtcpXrPacket.kt:20).

## Rust design

`RtcpPacket::Xr { .. }` enum variant with no payload beyond the borrowed buffer slice. Port as a pass-through variant: parse validates only type and length (facts 1-2), consumes no bytes, and terminates drops it. Decision: port as-is; implementing RFC 3611 block parsing is out of scope until a requirement appears (none exists in docs/02 to docs/07). This keeps the wire-safe skip behavior that stock clients depend on.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations are the one subtype object per XR; Rust's enum variant removes even that. Copies: none. No locks, no syscalls. At 10x scale: XRs arrive only during screenshare sessions; cost is negligible.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Zero-field enum variant over the borrowed slice | Removes the object allocation per XR | low | The stub carries no data; the type tag alone suffices (docs/10#2 S4) |

## Tests and fixtures

No upstream unit test exists for RtcpXrPacket; this is the written reason for the empty `tests_to_port`. Acceptance: the `fixtures/rtcp/` compound fixture set includes an XR sub-packet that must parse as XR and be skipped at the right offset (compound length arithmetic, fact 2). That fixture rides with the CompoundRtcpPacket record.

## Open questions

- none
