---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/ByteBufferUtils.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/util/ByteBufferUtils.kt
lang: kt
loc: 26
kind: source
priority: 0
target: bridge
subsystem: media.util
status: done
decision: drop
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/util/ByteBufferUtilsKtTest.kt"]
fixtures_needed: []
links: []
---
## Purpose

Two test-convenience overloads named `byteBufferOf` that wrap varargs into a read-write `java.nio.ByteBuffer` (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/ByteBufferUtils.kt:21-26). The file exists to make literal byte fixtures readable in tests.

## In the system

The file's own TODO questions its placement: "i think these should only be used for tests. Move them?" (ByteBufferUtils.kt:20). A grep over the tree confirms test-only use: `rtp` tests (`RtcpSrPacketTest`, `RtcpFbTccPacketTest`, `RtcpFbNackPacketTest`, `RtcpFbRembPacketTest`, `ByteBufferExtensionsTest`, `ByteBufferUtilsKtTest`) and `jitsi-media-transform` test utilities (`Pcap.kt`, `SrtpSample.kt`). No main-tree code calls it.

## Behavior notes

1. `byteBufferOf(vararg Byte)` wraps the array with `ByteBuffer.wrap` (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/ByteBufferUtils.kt:21).
2. `byteBufferOf(vararg Number)` truncates each element with `toByte()` before wrapping, so `0xFF` and `0x1FF` produce the same byte (ByteBufferUtils.kt:23-25; pinned in jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/util/ByteBufferUtilsKtTest.kt:24-31).
3. The result is a heap-buffer view with position 0 and limit equal to length (fact 1).

## Rust design

Drop. Reason: the type it wraps, `java.nio.ByteBuffer`, does not exist in the Rust port; the Rust wire types borrow `&[u8]` and `bytes::BytesMut` directly (see the Packet and BufferPool records). The helpers have no equivalent role: Rust test fixtures build byte arrays with `vec![...]`/`bytes!` macros or a small `fn buf(&[u8]) -> BytesMut` test helper in the crate's test module. Drop loses no behavior; fact 2's truncation becomes an explicit `as u8` cast at the fixture site, which is more visible than a silent `toByte()`.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Test-only convenience code; it never runs on a data path (docs/10#5 items 1-5 do not apply) |

## Tests and fixtures

`tests_to_port` is empty. Port `ByteBufferUtilsKtTest.kt` neither: its one assertion pins the `Number`-to-`Byte` truncation of fact 2, which the Rust fixture-helper design makes explicit. The tests that use `byteBufferOf` port with their own files and construct inputs directly.

## Open questions

- none
