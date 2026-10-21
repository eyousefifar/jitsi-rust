---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Sources.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri2/Sources.java
lang: java
loc: 117
kind: source
priority: 0
target: protocol
subsystem: protocol.colibri2
status: done
decision: replace
risk: medium
requirements: [R-pr-001]
touchpoints: ["sources@jitsi:colibri2"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["src/test/java/org/jitsi/xmpp/extensions/colibri2/Colibri2IQTest.java"]
fixtures_needed: ["colibri2/sources-fid-synthetic"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/IqProviderUtils.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/MediaSource.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/AbstractConferenceEntity.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Extensions.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializer.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONDeserializer.kt]]"
---

## Purpose

The `<sources>` element (namespace `jitsi:colibri2`): an ordered list of [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/MediaSource.java]] children. It is the advertised source set of one endpoint or relay, and also the envelope for bridge feedback sources in `conference-modified` responses.

## In the system

A child of any conference entity: `AbstractConferenceEntity` holds at most one and exposes `getSources()` (jitsi-xmpp-extensions:.../AbstractConferenceEntity.java:102-105, 136-139). The focus builds it from the endpoint's source set via `toColibriMediaSources` (jicofo:.../Extensions.kt:93-95, record fact 2). The bridge consumes it per media-source (SSRC adds, group associations, visitor rejection, video-clear semantics — Colibri2ConferenceHandler.kt:280-311). Response feedback sources use the same element at IQ level, parsed by the focus `parseSources` (Extensions.kt:39-58, record fact 1). Provider registered at IqProviderUtils.java:159-160.

## Behavior notes

1. Element `sources`, namespace `jitsi:colibri2`; no attributes (jitsi-xmpp-extensions:.../Sources.java:33-43).
2. Media-source children keep insertion order (Sources.java:56-64, 69-72).
3. Presence is meaningful, not just contents: if `<sources>` was signaled but holds no video `media-source`, the bridge clears the endpoint's video sources ("Assume a message can only contain one source per media type") (Colibri2ConferenceHandler.kt:298-307).
4. A visitor endpoint with any media source is `bad_request` (Colibri2ConferenceHandler.kt:280-285). Relay-side parsing is more lenient: audio sources with no SSRCs are dropped with a warning, video goes through `MediaSourceFactory`, other media types are dropped (Colibri2ConferenceHandler.kt:530-554).

## Rust design

`decision: replace`. `struct Sources { media_sources: Vec<MediaSource> }` in `crates/protocol`, always serialized (never as an empty self-closed element unless the sender did so — mirror input). Order preserved (fact 2). The clear-on-absent-video semantics of fact 3 are handler behavior; keep the protocol type a plain container so the handler port owns those rules.

## Performance opportunities

None applies. One Vec per endpoint modify; the cost sits in the `MediaSource` children and is budgeted in their record (docs/10-performance-playbook.md#5: per-control-message, no locks, no syscalls).

## Tests and fixtures

Round-trip in `src/test/java/org/jitsi/xmpp/extensions/colibri2/Colibri2IQTest.java` (worklist item). Reuse fixture `colibri2/sources-fid-synthetic` (defined in the MediaSource record) and add the response-side feedback-sources fixture there; both faces of this element are covered by those two files.

## Open questions

none
