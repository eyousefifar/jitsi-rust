---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/colibri2/Colibri2UtilTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/colibri2/Colibri2UtilTest.kt
lang: kt
loc: 50
kind: test
priority: 2
target: bridge
subsystem: control.colibri2
status: done
decision: port
risk: low
requirements: []
touchpoints: ["colibri2-error"]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/colibri2/Colibri2UtilTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2Util.kt]]"
---

## Purpose

Checks the two colibri2 error-IQ factories: conference-already-exists and conference-not-found.

## In the system

`parseIQ(xml)` helper round-trips a Stanza XML string through Smack's parser, so the test also pins the wire XML of the error IQs.

## Behavior notes

1. `createConferenceAlreadyExistsError` produces an IQ whose `Colibri2Error` extension has reason `CONFERENCE_ALREADY_EXISTS` (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/colibri2/Colibri2UtilTest.kt:29-36).
2. `createConferenceNotFoundError` produces reason `CONFERENCE_NOT_FOUND` (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/colibri2/Colibri2UtilTest.kt:39-46).
3. The error IQ XML is parsed back with `PacketParserUtils.parseIQ`, proving the emitted XML round-trips (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/colibri2/Colibri2UtilTest.kt:50).

## Rust design

Port as `crates/bridge/tests/colibri2_util_test.rs`: build both error responses, serialize to XML, and assert reason codes; keep the XML string fixtures from the test inline.

## Performance opportunities

none applies — factory unit test.

## Tests and fixtures

Port as-is; the embedded XML strings are the vectors.

## Open questions

none
