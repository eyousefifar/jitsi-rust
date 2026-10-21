---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/SdesHeaderExtension.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/SdesHeaderExtension.kt
lang: kt
loc: 56
kind: source
priority: 0
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: low
requirements: [R-mx-006, R-mx-007]
touchpoints: [RTP, "http://jabber.org/protocol/rtp-mid"]
rust_crates: []
perf_items: 0
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/rtp/header_extensions/SdesHeaderExtensionTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/MidStamper.kt]]"
---

## Purpose

Codec for the RFC 7941 SDES text item extension, used in Jitsi for MID (and potentially RID) values. Get and set the text value in place inside an extension's data bytes.

## In the system

`MidStamper` writes the per-SSRC MID on outgoing packets under SSRC rewriting, sized exactly `mid.length` when it calls `addHeaderExtension` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/MidStamper.kt:53-60). The extension id comes from the negotiated `rtp-mid` mapping (MidStamper.kt:45-48). The docs/04 table names `http://jabber.org/protocol/rtp-mid` as the MID extension URI.

## Behavior notes

1. `setTextValue` writes the string's US-ASCII bytes into the extension data with `System.arraycopy`; `getTextValue` decodes with US-ASCII (SdesHeaderExtension.kt:39-54).
2. The upstream comment explains the charset choice: RFC 7941 specifies UTF-8 in RTP, but MID and RID are ASCII-only per RFC 5888/4566, so the code deliberately supports ASCII only (SdesHeaderExtension.kt:40-43).
3. `setTextValue` guards the length with `assert` (`buffer size doesn't match SDES value length`), which the JVM may run with assertions disabled; the real contract is that the caller sized the extension to the value length (SdesHeaderExtension.kt:35). MidStamper satisfies it by passing `mid.length` to `addHeaderExtension` (MidStamper.kt:59).
4. The class handles only the one-byte header format; the header comment says two-byte is unsupported (SdesHeaderExtension.kt:22-24). The `RtpPacket` picker can still place an SDES value in a two-byte block when ids are >= 15 (RtpPacket.kt:295-304); this class reads/writes only the data area, so it is format-agnostic in practice — unverified beyond these two files: no test covers a two-byte-encoded MID.

## Rust design

`fn get_text(buf: &[u8]) -> &str` (ASCII, `from_utf8` unchecked is safe for validated input — use `std::str::from_utf8` and treat invalid as a parse error instead, since MID is ASCII by spec) and `fn set_text(buf: &mut [u8], value: &str) -> Result<(), SdesError>` with an explicit length equality check (fact 3 upgrades the JVM `assert` to a real check). No allocation on either path.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations: zero on write; `getTextValue` allocates a String per call (SdesHeaderExtension.kt:43). The Rust `&str` return removes it.
2. Copies: one `arraycopy` of the MID bytes on write; unavoidable and tiny.
3. Locks: none. 4. Syscalls: none.
5. At 10x scale: one stamp per outgoing packet when rtp-mid demux is negotiated; a few bytes of copy. Nothing breaks first.
6. Technique: none applies.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Return a borrowed `&str` from `get_text` | Removes a String allocation per read on demux paths | low | Callers only compare or log the MID; docs/10#5 item 1 |

## Tests and fixtures

Port `rtp/src/test/kotlin/org/jitsi/rtp/rtp/header_extensions/SdesHeaderExtensionTest.kt` (round-trip, length mismatch). Pure logic; no fixture needed (`fixtures_needed` empty). MID end-to-end semantics are gated by the MidStamper record's tests.

## Open questions

- none
