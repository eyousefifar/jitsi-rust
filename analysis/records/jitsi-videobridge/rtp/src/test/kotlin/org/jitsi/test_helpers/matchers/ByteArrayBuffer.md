---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/test_helpers/matchers/ByteArrayBuffer.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/test_helpers/matchers/ByteArrayBuffer.kt
lang: kt
loc: 43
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
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/ByteArrayBuffer.kt]]"
---
## Purpose

Test infrastructure: offset-and-length equality for `ByteArrayBuffer` views — compares `buffer[offset..offset+length]` between two views, not whole arrays (record [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/ByteArrayBuffer.kt]], jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/test_helpers/matchers/ByteArrayBuffer.kt:23-35).

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract. `unverified` until the port pass exercises it.
2. Structure (citation-gate pass, grep-verified): the file declares `ByteArrayBuffer` (ByteArrayBuffer.kt:22), `haveSameContentAs` (ByteArrayBuffer.kt:36).

## Rust design

Rust slices make this `assert_eq!(&a[..], &b[..])`; the offset-window semantics vanish. Nothing to port beyond noting that any Rust buffer-view type's tests must compare windows, not allocations.

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

`tests_to_port` is empty: infrastructure with no dedicated upstream test; acceptance rides with the tests that use it.

## Open questions

None.
