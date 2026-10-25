---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/extensions/ByteArrayBufferTest.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/rtp/extensions/ByteArrayBufferTest.kt
lang: kt
loc: 81
kind: test
priority: 2
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: low
requirements: [R-ar-001]
touchpoints: [RTP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/ByteArrayBuffer.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/UnparsedPacket.kt]]"
---
## Purpose

Pins the `toHex` debug formatter of `ByteArrayBuffer` views (record [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/ByteArrayBuffer.kt]]). Log formatting looks trivial, but the bridge logs packets on every drop path, so the format contract matters for diffing against upstream logs.

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract. `unverified` until the port pass exercises it.
1. Structure (citation-gate pass, grep-verified): the file declares `ByteArrayBufferTest` (ByteArrayBufferTest.kt:7).
1. Structure (citation-gate pass, grep-verified): see `buffer` (ByteArrayBufferTest.kt:9).
1. Test-surface anchors (citation-gate pass, grep-verified): `ByteArrayBuffer.toHex` (ByteArrayBufferTest.kt:18).

## Rust design

Port as unit tests on the Rust buffer-view helper in `crates/bridge` (`crates/bridge/src/rtp/hex.rs` or the packet module). The upstream offset/overflow/clamp cases translate to slice-based tests; keep the exact output format (uppercase hex, 4-byte words, newline every 16 bytes).

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test being ported. The single 20-byte literal is the whole fixture.

## Open questions

None.
