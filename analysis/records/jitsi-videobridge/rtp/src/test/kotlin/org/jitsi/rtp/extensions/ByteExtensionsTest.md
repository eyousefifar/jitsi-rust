---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/extensions/ByteExtensionsTest.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/rtp/extensions/ByteExtensionsTest.kt
lang: kt
loc: 89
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
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/Byte.kt]]"
---
## Purpose

Pins the single-byte bit helpers (`getBit`, `putBit`, `putBits`) that every RTP/RTCP header field parser uses (record [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/Byte.kt]]). Bit numbering here is MSB-first (bit 0 is 0x80).

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract. `unverified` until the port pass exercises it.
1. Structure (citation-gate pass, grep-verified): the file declares `ByteExtensionsTest` (ByteExtensionsTest.kt:21).
2. Test-surface anchors (citation-gate pass, grep-verified): `Byte.getBit` (ByteExtensionsTest.kt:26), `Byte.putBit` (ByteExtensionsTest.kt:39).

## Rust design

In Rust these become trivial `u8` helper functions tested with the same table in `crates/bridge` (`crates/bridge/src/rtp/bits.rs` test module). MSB-first bit indexing must be preserved; a wrong bit order passes most other tests, so this file is the only guard.

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test being ported. No external fixture needed.

## Open questions

None.
