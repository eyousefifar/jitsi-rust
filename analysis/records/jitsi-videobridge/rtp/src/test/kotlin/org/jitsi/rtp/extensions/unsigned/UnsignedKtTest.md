---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/extensions/unsigned/UnsignedKtTest.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/rtp/extensions/unsigned/UnsignedKtTest.kt
lang: kt
loc: 54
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
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/unsigned/Unsigned.kt]]"
---
## Purpose

Pins the signed-to-unsigned widening helpers `toPositiveInt`/`toPositiveLong` (record [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/unsigned/Unsigned.kt]]). These exist because Kotlin has no unsigned byte; the whole library reads wire bytes through them.

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract. `unverified` until the port pass exercises it.
1. Structure (citation-gate pass, grep-verified): the file declares `UnsignedKtTest` (UnsignedKtTest.kt:22).
2. Test-surface anchors (citation-gate pass, grep-verified): `converting a byte to a positive int` (UnsignedKtTest.kt:27), `converting a short to a positive int` (UnsignedKtTest.kt:37).

## Rust design

No Rust code needs porting; the helpers vanish into `as` casts. Keep the three boundary lists as a smoke test so any future `i32`-typed field reader fails here first.

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test being ported. No external fixture needed.

## Open questions

None.
