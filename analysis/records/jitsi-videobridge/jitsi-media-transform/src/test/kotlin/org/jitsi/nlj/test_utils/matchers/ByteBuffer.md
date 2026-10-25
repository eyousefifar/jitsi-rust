---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/test_utils/matchers/ByteBuffer.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/test_utils/matchers/ByteBuffer.kt
lang: kt
loc: 31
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
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/RtpPacketExtensionsKtTest.kt]]"
---
## Purpose

Kotest matcher `haveSameContentAs(expected: ByteBuffer)` built on `compareToFromBeginning`: compares two byte buffers from index 0 regardless of their `position`, with hex-dump failure output.

## In the system

Consumed by `RtpPacketExtensionsKtTest` (see [[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/RtpPacketExtensionsKtTest.kt]]) to check a shifted payload.

## Behavior notes

1. The comparison uses `compareToFromBeginning(expected) == 0`, i.e. position-independent, from-offset-0 comparison (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/test_utils/matchers/ByteBuffer.kt:25-31).
1. Structure (citation-gate pass, grep-verified): the file declares `haveSameContentAs` (ByteBuffer.kt:24).
1. Test-surface anchors (citation-gate pass, grep-verified): `test` (ByteBuffer.kt:26).

## Rust design

Slices compare position-free by nature; the shared `assert_same_content` helper in `crates/bridge::test_support` covers this record. No separate port.

## Performance opportunities

none applies — test-only code, never on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

`tests_to_port` is empty: test infrastructure, exercised by the ported `RtpPacketExtensions` test. No fixtures.

## Open questions

none
