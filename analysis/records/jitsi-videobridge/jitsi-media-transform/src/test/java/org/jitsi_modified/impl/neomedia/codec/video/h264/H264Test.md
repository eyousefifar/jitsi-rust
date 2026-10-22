---
id: jitsi-videobridge:jitsi-media-transform/src/test/java/org/jitsi_modified/impl/neomedia/codec/video/h264/H264Test.java
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/java/org/jitsi_modified/impl/neomedia/codec/video/h264/H264Test.java
lang: java
loc: 170
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-002]
touchpoints: [H264, STAP-A]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/h264/H264.java]]"
---

## Purpose

JUnit tests for the two `H264` static helpers: big-endian `getUint16` and STAP-A NALU-length validation. It pins the byte-level STAP-A layout that RTP depacketizers must honor.

## In the system

Acceptance check for the `H264` helper record. All cases call `verifyStapANaluLengths` through `buildAndVerifyStapA`, which builds a STAP-A payload from NALU sizes at an offset (jitsi-videobridge:jitsi-media-transform/src/test/java/org/jitsi_modified/impl/neomedia/codec/video/h264/H264Test.java:54-64).

## Behavior notes

1. `getUint16` reads big-endian 16-bit values, honors an offset, and handles each byte's sign bit (jitsi-videobridge:jitsi-media-transform/src/test/java/org/jitsi_modified/impl/neomedia/codec/video/h264/H264Test.java:69-92).
2. A STAP-A with zero payload passes; a length below one NALU header (1 or 2 bytes) fails (jitsi-videobridge:jitsi-media-transform/src/test/java/org/jitsi_modified/impl/neomedia/codec/video/h264/H264Test.java:95-105).
3. Declared length exceeding the buffer fails; a valid single-NALU packet passes (jitsi-videobridge:jitsi-media-transform/src/test/java/org/jitsi_modified/impl/neomedia/codec/video/h264/H264Test.java:108-117).
4. NALU lengths with the high bit set (0xfffe) must not loop forever and validate correctly; multi-NALU packets fail on a short second header or short total length (jitsi-videobridge:jitsi-media-transform/src/test/java/org/jitsi_modified/impl/neomedia/codec/video/h264/H264Test.java:145-169).

## Rust design

`decision: port`. Target `crates/bridge::rtp::h264::stap_a_tests`, active only if the H264 depacketizer is revived (the [[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/h264/H264.java]] record is reference-only for now). Port the case table verbatim; `getUint16` becomes `u16::from_be_bytes`, so only the STAP-A walk tests survive. Offset 1 in every case keeps the sign-extension path exercised.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

Already listed in the source record's `tests_to_port`. Vector extracts: `{0x00,0x00}->0`, `{0xff,0xff}->0xffff`, `{0x12,0x34}->0x1234` with offset variants; STAP-A byte cases `[kStapA]` length 0/1/2/3, `[kStapA,0,1,0xfa]` length 3 pass, and NALU-size sets `{0}`, `{10}`, `{10,10}` with length minus 1 or minus first header failing. No fixtures.

## Open questions

none
