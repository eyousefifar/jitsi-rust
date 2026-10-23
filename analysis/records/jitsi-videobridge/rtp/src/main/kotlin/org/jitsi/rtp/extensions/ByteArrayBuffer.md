---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/ByteArrayBuffer.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/extensions/ByteArrayBuffer.kt
lang: kt
loc: 23
kind: source
priority: 0
target: bridge
subsystem: media.util
status: done
decision: drop
risk: low
requirements: [R-mx-002]
touchpoints: [RTP]
rust_crates: []
perf_items: 1
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/extensions/ByteArrayBufferTest.kt", "rtp/src/test/kotlin/org/jitsi/test_helpers/matchers/ByteArrayBuffer.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/bytearray/ByteArrayExtensions.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt]]"
---
## Purpose

One function: `ByteArrayBuffer.toHex(maxBytes)` — debug hex rendering of the visible segment of any packet (it delegates to `ByteArray.toHex`).

## In the system

Every `Packet` is a `ByteArrayBuffer`, so this is the `packet.toHex(...)` call in debug logging: the RED handler prints 50 bytes of a mangled packet (AudioRedHandler.kt:276) and the VP9 parser prints 80 bytes on a parse failure (Vp9Parser.kt:130). Formatting only; never on the data path.

## Behavior notes

1. `toHex` renders `buffer[offset .. offset + min(maxBytes, length)]` via `ByteArray.toHex(offset, ...)` (ByteArrayBuffer.kt:22-23; implementation at ByteArrayExtensions.kt:112-137).
2. Output groups 4 bytes with a space and 16 bytes with a newline (ByteArrayExtensions.kt:122-127).
3. Upstream test `rtp/src/test/kotlin/org/jitsi/rtp/extensions/ByteArrayBufferTest.kt` pins the format.

## Rust design

Drop. Reason: debug formatting maps to a Rust `Debug`/`Display` impl or a `hex`-style helper on the packet slice. No wire behavior depends on it. The ported parser error paths (RED, VP9) keep a bounded hex dump in their log lines so triage parity is preserved.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): the only cost would be building hex strings on the packet path. Upstream already confines it to error logging; the Rust port must keep it behind log-level checks so the string is built only when the level is enabled. No other technique applies.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Lazy hex formatting behind log-level checks | Zero cost when debug logs are off | low | Checklist item 1: string building is allocation-heavy and must never run per packet |

## Tests and fixtures

No port needed; formatting parity is cosmetic. No fixture.

## Open questions

none.
