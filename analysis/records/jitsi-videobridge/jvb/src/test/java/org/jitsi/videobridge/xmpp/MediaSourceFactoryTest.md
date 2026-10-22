---
id: jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/xmpp/MediaSourceFactoryTest.java
repo: jitsi-videobridge
path: jvb/src/test/java/org/jitsi/videobridge/xmpp/MediaSourceFactoryTest.java
lang: java
loc: 301
kind: test
priority: 2
target: bridge
subsystem: control.signaling-media
status: done
decision: port
risk: medium
requirements: []
touchpoints: ["ssrc-simulcast-group", "rtx", "source-name"]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/xmpp/MediaSourceFactoryTest.java"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/MediaSourceFactoryTest.kt]]"
---

## Purpose

The main `MediaSourceFactory` suite: builds `MediaSourceDesc` trees from `SourcePacketExtension`s and FID/simulcast groups, and pins SSRC/layer accounting.

## In the system

Source record for the factory does not exist yet; this test record links its Kotlin sibling. Factory output feeds allocation (cc/allocation) and Endpoint track setup.

## Behavior notes

1. A single source with two spatial layers in a simulcast group yields `numRtpLayers() == 3` and `primarySSRC` equal to the video SSRC (jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/xmpp/MediaSourceFactoryTest.java:60-72).
2. An FID group associates the RTX SSRC as a secondary SSRC of type RTX on the first encoding (jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/xmpp/MediaSourceFactoryTest.java:77-95).
3. A 3-encoding simulcast stream yields 9 RTP layers total and per-encoding primary/RTX SSRC pairs in order (jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/xmpp/MediaSourceFactoryTest.java:148-201).
4. An empty simulcast group and missing source names are error cases (jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/xmpp/MediaSourceFactoryTest.java:205 onward; Kotlin sibling pins the exact message).

## Rust design

Port as `crates/bridge/tests/media_source_factory_test.rs`. Port the source-extension builders as fixture functions producing SSRC lists + group lists; assert layer counts and SSRC associations. Reuse for the protocol crate's source types if shared.

## Performance opportunities

none applies — signaling-descriptor construction test.

## Tests and fixtures

Port fully. Vectors: the SSRC/group integer sets per test method (1 source + FID; 3 simulcast encodings + RTX).

## Open questions

none
