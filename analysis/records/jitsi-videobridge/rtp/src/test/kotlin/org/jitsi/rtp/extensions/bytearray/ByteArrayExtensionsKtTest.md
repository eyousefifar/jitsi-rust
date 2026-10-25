---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/extensions/bytearray/ByteArrayExtensionsKtTest.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/rtp/extensions/bytearray/ByteArrayExtensionsKtTest.kt
lang: kt
loc: 57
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
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/bytearray/ByteArrayExtensions.kt]]"
---
## Purpose

Pins big-endian `getShort`/`putShort` and `getInt`/`putInt` on byte arrays (record [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/bytearray/ByteArrayExtensions.kt]]). The all-ones rows are the load-bearing cases: they prove unsigned interpretation.

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract. `unverified` until the port pass exercises it.
1. Structure (citation-gate pass, grep-verified): the file declares `ByteArrayExtensionsKtTest` (ByteArrayExtensionsKtTest.kt:25).
2. Test-surface anchors (citation-gate pass, grep-verified): `ByteArray.getShort/putShort` (ByteArrayExtensionsKtTest.kt:28), `ByteArray.getInt/putInt` (ByteArrayExtensionsKtTest.kt:42).

## Rust design

Rust's `u16`/`u32` from-be-bytes make most of this moot; port as four assertions in the shared byte-helper test module of `crates/bridge` to keep parity with the round-trip direction (write then compare bytes).

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test being ported. No external fixture needed.

## Open questions

None.
