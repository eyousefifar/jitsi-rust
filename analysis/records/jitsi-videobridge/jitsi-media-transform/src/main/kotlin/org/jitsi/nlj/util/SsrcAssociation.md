---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/SsrcAssociation.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/SsrcAssociation.kt
lang: kt
loc: 49
kind: source
priority: 0
target: bridge
subsystem: media.util
status: done
decision: port
risk: low
requirements: []
touchpoints: [RTP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/SsrcAssociationStore.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/SsrcAssociationType.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
---

## Purpose

A value object linking two SSRCs of one media source: a primary SSRC, a secondary SSRC, and the association type. Two subclasses mark ownership: `LocalSsrcAssociation` belongs to the endpoint itself, `RemoteSsrcAssociation` belongs to another endpoint (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/SsrcAssociation.kt:21-49).

## In the system

The jvb layer creates them: `Endpoint.onNewSsrcAssociation` picks `LocalSsrcAssociation` when the signaled endpoint id equals its own id and `RemoteSsrcAssociation` otherwise, then feeds the transceiver (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:574-583); `Relay` mirrors that logic (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt:660-664); `Colibri2ConferenceHandler` builds a `LocalSsrcAssociation` from the first two sources of an SSRC group (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt:382). `StreamInformationStoreImpl.addSsrcAssociation` dispatches on the subclass into the local or remote [[jitsi-videobridge:.../util/SsrcAssociationStore.kt]] (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt:215-220). The type enum is [[jitsi-videobridge:.../rtp/SsrcAssociationType.kt]] with values RTX, SIM, FEC (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/SsrcAssociationType.kt:19-23).

## Behavior notes

1. The base class only stores `primarySsrc`, `secondarySsrc`, `type` and renders `"secondary -> primary (type)"` (SsrcAssociation.kt:21-27).
2. `LocalSsrcAssociation` means the processor of the association also owns the two SSRCs (SsrcAssociation.kt:29-38).
3. `RemoteSsrcAssociation` means the SSRCs belong to another endpoint (SsrcAssociation.kt:40-49).
4. The subclasses add no fields; dispatch is purely on class identity (SsrcAssociation.kt:34-38, 45-49).

## Rust design

One struct with an origin tag instead of a class hierarchy: `struct SsrcAssociation { primary: u32, secondary: u32, kind: SsrcAssociationType, origin: SsrcOrigin }` with `enum SsrcOrigin { Local, Remote }`. Dispatch in `StreamInformationStore` becomes a `match` on `origin`, preserving fact 4's behavior. `Copy`/`Clone` derives; no locks, no async. The `toString` becomes the same `Display` string used by debug state.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1)-(4) zero: a plain value created on signaling. (5) nothing at scale. (6) none applies.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | signaling-time value object (docs/10#5 item 6) |

## Tests and fixtures

Written reason for the empty list: no upstream unit test targets this file. It appears as a constructor argument across the consumer suites (for example `RetransmissionSenderTest` at jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/outgoing/RetransmissionSenderTest.kt:66 and the module factories at jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/ReceiverFactory.kt:69, SenderFactory.kt:66). Those suites exercise it; no separate fixture is needed.

## Open questions

- none
