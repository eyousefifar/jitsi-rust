---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/ReceiverFactory.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/ReceiverFactory.kt
lang: kt
loc: 76
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-001, R-mx-006]
touchpoints: [RTP, RTCP, SRTP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/SrtpTransformerFactory.kt]]"
---

## Purpose

Constructs a fully configured `RtpReceiverImpl` for the harnesses: SRTP transformers, payload types, extension map, and SSRC associations from one `SrtpData` bundle.

## In the system

Called by EndToEndHarness, RtpReceiverHarness, and RtpReceiverNoNewBufferTest in this package.

## Behavior notes

1. The receiver id is a random long; the RTCP sender callback defaults to a no-op (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/ReceiverFactory.kt:45-51).
2. SRTP transformers are set before any packet flows; payload types, extension mappings, and SSRC associations are registered on a fresh `StreamInformationStoreImpl` afterwards (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/ReceiverFactory.kt:48-72).
3. SSRC associations use `LocalSsrcAssociation` (receiver perspective), pairing primary with RTX secondary SSRCs (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/ReceiverFactory.kt:67-71).

## Rust design

Port as a `test_support::make_receiver(config) -> RtpReceiver` builder over the ported receiver, taking the same four inputs. The Rust port should make this a plain constructor with `#[cfg(test)]`. Safe: wiring only.

## Performance opportunities

none applies — test scaffolding.

## Tests and fixtures

`tests_to_port` is empty: this record is the upstream artifact. Port target: `crates/bridge::nlj::test_support::receiver_factory`. Its output is exercised by the EndToEndHarness port.

## Open questions

none
