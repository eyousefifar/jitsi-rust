---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/test_utils/matchers/ByteArrayBuffer/ByteArrayBuffer.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/test_utils/matchers/ByteArrayBuffer/ByteArrayBuffer.kt
lang: kt
loc: 43
kind: test
priority: 2
target: bridge
subsystem: test.infra
status: done
decision: port  # this file IS the test
risk: low
requirements: []
touchpoints: []
rust_crates: [hex]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/SrtpDecryptTest.kt]]"
---
## Purpose

Kotest matcher `haveSameContentAs(expected: ByteArrayBuffer)` for jitsi-utils' offset+length buffer view. Like the `ByteArray` matcher, but compares `value.buffer[value.offset + i]` against `expected.buffer[expected.offset + i]` — only the logical window counts, not the backing array.

## In the system

Consumed by `SrtpDecryptTest` and `SrtpEncryptTest` (see [[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/SrtpDecryptTest.kt]]) to compare decrypted/encrypted packets, which are offset views into larger arrays, against `SrtpSample` goldens.

## Behavior notes

1. Compares logical lengths first (`expected.length != value.length`), then bytes within the window, honoring each side's own offset (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/test_utils/matchers/ByteArrayBuffer/ByteArrayBuffer.kt:24-35).
2. Failure messages hex-dump the whole logical window via `toHex()` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/test_utils/matchers/ByteArrayBuffer/ByteArrayBuffer.kt:37-42).
1. Structure (citation-gate pass, grep-verified): the file declares `haveSameContentAs` (ByteArrayBuffer.kt:23).

## Rust design

The Rust port's packet buffers are `&[u8]` slices, so window semantics come free. Provide `assert_same_content(&[u8], &[u8])` in `crates/bridge::test_support` with hex-dump messages; one helper serves both matcher records.

## Performance opportunities

none applies — test-only code, never on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

`tests_to_port` is empty: test infrastructure, exercised by the ported SRTP tests. No fixtures.

## Open questions

none
