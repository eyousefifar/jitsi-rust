---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/SenderFactory.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/SenderFactory.kt
lang: kt
loc: 77
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-003, R-mx-006]
touchpoints: [RTP, RTCP, SRTP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/SrtpTransformerFactory.kt]]"
---
## Purpose

Constructs a fully configured `RtpSenderImpl` for the harnesses: SRTP transformers, payload types, extensions, and remote SSRC associations, plus fixed local SSRCs.

## In the system

Called by EndToEndHarness and RtpSenderHarness in this package.

## Behavior notes

1. SSRC associations use `RemoteSsrcAssociation` (sender perspective), the mirror of the receiver factory's choice (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/SenderFactory.kt:64-68).
2. The factory sets dummy local SSRCs 123 (video) and 456 (audio) via `SetLocalSsrcEvent` so RTCP can be forwarded at all (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/SenderFactory.kt:70-72).
1. Structure (citation-gate pass, grep-verified): the file declares `SenderFactory` (SenderFactory.kt:35).

## Rust design

Port as `test_support::make_sender(config) -> RtpSender` next to the receiver builder, taking the same four inputs plus the two local SSRCs. Safe: wiring only.

## Performance opportunities

none applies — test scaffolding.

## Tests and fixtures

`tests_to_port` is empty: this record is the upstream artifact. Port target: `crates/bridge::nlj::test_support::sender_factory`. Exercised through the EndToEndHarness and RtpSenderHarness ports.

## Open questions

none
