---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/test_helpers/matchers/ByteArray.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/test_helpers/matchers/ByteArray.kt
lang: kt
loc: 42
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

Test infrastructure: the `haveSameContentAs` matcher for byte arrays, with failure messages that print both sides hex-dumped via `ByteArray.toHex` (defined in [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/bytearray/ByteArrayExtensions.kt]], jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/bytearray/ByteArrayExtensions.kt:112). No upstream test tests it; it is consumed by the ByteArrayExtensions, BYE, NACK, and report-block tests.

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract. `unverified` until the port pass exercises it.
1. Structure (citation-gate pass, grep-verified): the file declares `haveSameContentAs` (ByteArray.kt:22).
1. Test-surface anchors (citation-gate pass, grep-verified): `test` (ByteArray.kt:24).

## Rust design

In Rust this is `assert_eq!` on slices plus a hex-diff failure path. If plain `assert_eq!` output is not enough, add a tiny `hexdiff` helper in the shared test-support module of `crates/bridge`; do not add a crate dependency for it.

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

`tests_to_port` is empty: infrastructure with no dedicated upstream test; acceptance is that the ported tests which used it pass with equivalent failure diagnostics.

## Open questions

None.
