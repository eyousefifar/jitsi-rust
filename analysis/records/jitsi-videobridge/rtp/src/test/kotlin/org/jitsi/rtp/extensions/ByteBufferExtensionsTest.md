---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/extensions/ByteBufferExtensionsTest.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/rtp/extensions/ByteBufferExtensionsTest.kt
lang: kt
loc: 216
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
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/ByteBuffer.kt]]"
---
## Purpose

Pins the ByteBuffer extension helpers the whole `rtp` library leans on: 3-byte integer get/put, bitfield writes, zero-copy sub-buffer views, and in-buffer data shifts used by header-extension insertion and removal (record [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/ByteBuffer.kt]]).

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract. `unverified` until the port pass exercises it.
1. Structure (citation-gate pass, grep-verified): the file declares `ByteBufferExtensionsTest` (ByteBufferExtensionsTest.kt:26).
2. Test-surface anchors (citation-gate pass, grep-verified): `ByteBuffer` (ByteBufferExtensionsTest.kt:31), `put3Bytes` (ByteBufferExtensionsTest.kt:32).

## Rust design

The ByteBuffer view/shift semantics map to `bytes::BytesMut` split/`copy_within` in `crates/bridge`. Port the tests against that API: `subBuffer` becomes `BytesMut::split_off`/`slice`, shifts become `copy_within`, and the limit-growth case asserts capacity behavior. The 3-byte and bitfield helpers get direct unit tests.

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test being ported. Vectors are the inline literals cited above; no external capture needed.

## Open questions

None.
