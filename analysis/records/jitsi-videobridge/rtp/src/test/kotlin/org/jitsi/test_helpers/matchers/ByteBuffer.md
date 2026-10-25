---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/test_helpers/matchers/ByteBuffer.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/test_helpers/matchers/ByteBuffer.kt
lang: kt
loc: 31
kind: test
priority: 2
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: low
requirements: [R-ar-001]
touchpoints: [RTP]
rust_crates: [bytes]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/ByteBuffer.kt]]"
---
## Purpose

Test infrastructure: buffer equality via `compareToFromBeginning`, i.e. compare from index 0 regardless of the buffers' current positions, with hex-dump failure output (record [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/ByteBuffer.kt]], jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/test_helpers/matchers/ByteBuffer.kt:25-31). Used by the SR, REMB, and NACK serialization tests.

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract. `unverified` until the port pass exercises it.
1. Structure (citation-gate pass, grep-verified): the file declares `haveSameContentAs` (ByteBuffer.kt:24).
1. Test-surface anchors (citation-gate pass, grep-verified): `test` (ByteBuffer.kt:26).

## Rust design

`Bytes`/`BytesMut` comparison in Rust is already position-free. No port needed; the requirement it encodes (position-independent comparison) is native behavior. Note it so port authors do not accidentally compare only remaining slices.

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

`tests_to_port` is empty: infrastructure with no dedicated upstream test; acceptance rides with the serialization tests that use it.

## Open questions

None.
