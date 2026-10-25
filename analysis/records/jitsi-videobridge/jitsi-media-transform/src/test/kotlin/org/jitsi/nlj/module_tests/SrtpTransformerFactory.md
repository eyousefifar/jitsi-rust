---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/SrtpTransformerFactory.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/SrtpTransformerFactory.kt
lang: kt
loc: 35
kind: test
priority: 2
target: bridge
subsystem: media.transport
status: done
decision: port
risk: low
requirements: [R-mx-001]
touchpoints: [SRTP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpUtil.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/ReceiverFactory.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/SenderFactory.kt]]"
---
## Purpose

One-call SRTP setup for the harnesses: maps an `SrtpData` bundle onto `SrtpUtil.initializeTransformer` and returns the paired encrypt/decrypt transformers.

## In the system

Called by both factories in this package; consumes `SrtpData` from test_utils.

## Behavior notes

1. All harness runs use `cryptex = false`; the upstream TODO says the cryptex case still has no tests (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/SrtpTransformerFactory.kt:26-33).
1. Structure (citation-gate pass, grep-verified): the file declares `SrtpTransformerFactory` (SrtpTransformerFactory.kt:23).

## Rust design

Port as `test_support::make_srtp_transformers(&SrtpData)` over the ported SRTP module. When the cryptex port lands, add the `cryptex = true` case the TODO asks for. Safe: test wiring.

## Performance opportunities

none applies — test scaffolding.

## Tests and fixtures

`tests_to_port` is empty: this record is the upstream artifact. Port target: `crates/bridge::nlj::test_support::srtp`. Covered behaviorally by the EndToEndHarness port.

## Open questions

none
