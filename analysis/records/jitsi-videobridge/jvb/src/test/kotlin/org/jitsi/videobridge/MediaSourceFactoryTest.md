---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/MediaSourceFactoryTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/MediaSourceFactoryTest.kt
lang: kt
loc: 44
kind: test
priority: 2
target: bridge
subsystem: control.signaling-media
status: done
decision: port
risk: low
requirements: []
touchpoints: [SSRC, "source-name"]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/MediaSourceFactoryTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/xmpp/MediaSourceFactory.java]]"
  - "[[jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/xmpp/MediaSourceFactoryTest.java]]"
---
## Purpose

Kotlin-side complement to the Java `MediaSourceFactoryTest`: pins the error thrown when a `SourcePacketExtension` has no source name.

## In the system

Source record for the factory is the Java test's record (linked). The Kotlin file also exports the `createSource(ssrc)` helper used only here. The in-file TODO asks for unification with the Java suite.

## Behavior notes

1. `createMediaSources(listOf(createSource(1)), emptyList())` with a nameless source throws `IllegalArgumentException` with message exactly "The 'name' is missing in the source description" (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/MediaSourceFactoryTest.kt:35-41).
2. Structure (citation-gate pass, grep-verified): the file declares `createSource` (MediaSourceFactoryTest.kt:25), `MediaSourceFactoryTest` (MediaSourceFactoryTest.kt:29).

## Rust design

Fold into the Java-side port: `crates/bridge/tests/media_source_factory_test.rs` gets the "missing name" error-message case alongside the Java cases. In Rust the error becomes a typed `MediaSourceFactoryError`.

## Performance opportunities

none applies — parser/validation unit test.

## Tests and fixtures

Port as one extra case in the media source factory suite; exact error text is the vector.

## Open questions

none
