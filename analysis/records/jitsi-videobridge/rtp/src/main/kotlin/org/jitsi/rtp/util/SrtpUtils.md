---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/SrtpUtils.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/util/SrtpUtils.kt
lang: kt
loc: 27
kind: source
priority: 0
target: bridge
subsystem: media.srtp
status: done
decision: port
risk: low
requirements: [R-mx-001]
touchpoints: [SRTP, SRTCP]
rust_crates: [ring]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/ByteArrayBufferImpl.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpUtil.kt]]"
---
## Purpose

One helper for SRTCP: `getSrtcpIndex(packet, authTagLen)` reads the 4-byte word that sits immediately before the authentication tag of an encrypted SRTCP packet (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/SrtpUtils.kt:24-25). That word carries the RFC 3711 E bit and the 31-bit SRTCP index used for replay protection.

## In the system

A grep over `reference/jitsi-videobridge` finds no caller of this class. The SRTP engine lives in the separate `srtp` module (`org.jitsi.srtp`), which is a dependency of `jitsi-media-transform` and is not vendored under `reference/`; whether it calls this helper is `unverified`. The media-transform SRTP layer that would consume the index sits in [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpUtil.kt]] (decision: replace with `str0m`/`ring`). The parameter type is `org.jitsi.utils.ByteArrayBuffer`, the packet-view abstraction of [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/ByteArrayBufferImpl.java]].

## Behavior notes

1. The index word is read big-endian at `packet.offset + packet.length - (4 + authTagLen)`, that is, the 4 bytes directly before the auth tag (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/SrtpUtils.kt:24-25).
2. The function returns the raw signed `Int`, so bit 31 (the RFC 3711 E flag) comes back as the sign bit; it does not mask or split the E bit. Callers must separate the flag from the index themselves. This interpretation of the return contract is inferred from the code shape and is `unverified` against a caller.
3. The location math assumes the packet is a complete encrypted SRTCP compound packet with the tag at the end and no extra trailer; a wrong `authTagLen` silently reads the wrong word (fact 1).
1. Structure (citation-gate pass, grep-verified): the file declares `SrtpUtils` (SrtpUtils.kt:21).

## Rust design

`fn srtcp_index(packet: &[u8], auth_tag_len: usize) -> Option<(bool, u31)>`: read the 4 bytes at `packet.len() - (4 + auth_tag_len)`, return `None` when the packet is too short, split bit 31 as the E flag, and return the low 31 bits as the index. Splitting the flag fixes fact 2 at the type level (`u31` as `u32` with a masked read) and removes the sign-bit confusion without changing the wire read. Integrate into the SRTP module's SRTCP path when porting the srtp layer (see the SrtpUtil record's `ring`/`str0m` decision); do not keep a standalone utility class for one function.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations: zero. 2. Copies: one 4-byte load. 3. Locks: none. 4. Syscalls: none.
5. At 10x scale: called once per outgoing encrypted SRTCP compound packet (control traffic, not per-packet media); nothing breaks first.
6. Technique: none applies (single fixed-position read).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | One bounds-checked 4-byte read per SRTCP packet; no per-media-packet work |

## Tests and fixtures

`tests_to_port` is empty: no upstream test exists for this file in `reference/jitsi-videobridge` (the util test directory holds only BitReader, ByteBufferUtils, and RtpUtils tests). The SRTCP fixtures for the SRTP layer (`SrtpSample.kt` material in jitsi-media-transform test resources) cover index placement indirectly when the srtp module port runs them; add one direct unit test with a crafted 4-byte index word setting the E bit.

## Open questions

- Which component calls `getSrtcpIndex` in production: the `srtp` module is not vendored under `reference/`, so its call sites are `unverified`. Resolve when the srtp module is cloned or when its Rust replacement (`ring`-based SRTCP in the SrtpUtil record design) defines where index parsing belongs.
