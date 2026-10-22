---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/ConferenceColibriQueueTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/ConferenceColibriQueueTest.kt
lang: kt
loc: 252
kind: test
priority: 2
target: bridge
subsystem: control.colibri2
status: done
decision: port
risk: medium
requirements: []
touchpoints: ["conference-modify@jitsi:colibri2", "colibri2-error"]
rust_crates: [tokio, mockall]
perf_items: 0
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/ConferenceColibriQueueTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ColibriQueue.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java]]"
---

## Purpose

Pins the interaction between `ColibriQueue` request serialization and conference expiration. Every queued/outstanding request must get a `conference_not_found` error IQ once the conference expires, and expiration is deferred while requests are pending.

## In the system

Extends `ConfigTest`. Drives `Conference.enqueueColibriRequest`/`handleColibriRequest` with real `ConferenceModifyIQ`s and a mock videobridge that records `expireConference`. Counter-asserts `ColibriQueue.expiredConferenceRequestsMetric`.

## Behavior notes

1. A request still queued when the conference expires gets `IQ.Type.error` with `item_not_found` plus a `Colibri2Error` of reason `CONFERENCE_NOT_FOUND`; the first (in-flight) request still gets a result (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/ConferenceColibriQueueTest.kt:58-83,244-251).
2. Requests enqueued after expiry, or dequeued before expiry but handled after, are answered `conference_not_found` and bump `expiredConferenceRequestsMetric` by exactly 1 each (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/ConferenceColibriQueueTest.kt:85-107).
3. Removing the last endpoint does not expire the conference while other requests are queued; a later request that leaves the conference empty with nothing pending triggers videobridge expiration (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/ConferenceColibriQueueTest.kt:109-143).
4. `addLocalEndpoint` on an expired conference throws `ConferenceExpiredException`, expires the endpoint, and never notifies the videobridge; `createLocalEndpoint`/`createRelay` also throw (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/ConferenceColibriQueueTest.kt:145-157,196-208).

## Rust design

Port as `crates/bridge/tests/conference_colibri_queue_test.rs`. Model `BlockingRequest` with an oneshot-gated callback inside a tokio task. Build `ConferenceModifyIQ` fixtures (empty modify, expire-endpoint modify, unknown-endpoint sources update) and assert the error IQ shape. Port the `shouldBeConferenceNotFound` matcher as a helper.

## Performance opportunities

none applies — concurrency-correctness test; the queue itself is measured elsewhere.

## Tests and fixtures

Port fully; the IQ builders at lines 218-227 are the fixture generators to copy. No binary fixtures.

## Open questions

none
