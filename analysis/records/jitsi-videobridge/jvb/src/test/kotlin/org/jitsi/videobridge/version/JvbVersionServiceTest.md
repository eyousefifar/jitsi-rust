---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/version/JvbVersionServiceTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/version/JvbVersionServiceTest.kt
lang: kt
loc: 45
kind: test
priority: 2
target: bridge
subsystem: control.version
status: done
decision: port
risk: low
requirements: []
touchpoints: ["jabber:iq:version"]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/version/JvbVersionServiceTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/version/JvbVersionService.kt]]"
---
## Purpose

Tests version-string parsing for the version IQ and stats reporting.

## In the system

`JvbVersionService` builds `Version` objects consumed by the version REST/XMPP responders. No upstream source record found beyond the service; test is pure.

## Behavior notes

1. A valid version string parses into applicationName "JVB", major 2, minor 1, and nightly build id "296-g817c1a45" (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/version/JvbVersionServiceTest.kt:24-31).
2. A null/unparseable input falls back to defaults: applicationName "JVB", major 2, minor 1, `nightlyBuildID == null` (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/version/JvbVersionServiceTest.kt:34-40).
1. Structure (citation-gate pass, grep-verified): the file declares `JvbVersionServiceTest` (JvbVersionServiceTest.kt:21).

## Rust design

Port as a unit test on the version parser in `crates/bridge` (e.g. `crates/bridge/tests/version_test.rs`). Vectors: "2.1-..." nightly string and the None case.

## Performance opportunities

none applies — parser unit test.

## Tests and fixtures

Port as-is; no external fixtures.

## Open questions

none
