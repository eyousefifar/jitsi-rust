---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ColibriQueue.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/ColibriQueue.kt
lang: kt
loc: 138
kind: source
priority: 1
target: bridge
subsystem: control.colibri2
status: done
decision: port
risk: medium
requirements: [R-fc-005, R-xs-002]
touchpoints: ["conference-modify@jitsi:colibri2", "colibri2-error"]
rust_crates: [tokio]
perf_items: 1
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/ConferenceColibriQueueTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/XmppConnection.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2Util.kt]]"
---
## Purpose

The per-conference ordered queue of colibri2 XMPP requests. It is an unbounded `PacketQueue` over `XmppConnection.ColibriRequest` whose notable behavior is its drop policy: a request released after queue close is answered with a `conference_not_found` error instead of being silently dropped, because jicofo treats that as a stale session and re-invites, while an unanswered request times out and marks the whole bridge non-operational (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ColibriQueue.kt:33-46, 53-62, issue #2462).

## In the system

`Conference` constructs one `ColibriQueue` with `this::handleColibriRequest` as the handler (Conference.java:210, 340) and enqueues requests from `Videobridge.handleColibriRequest` (Videobridge.java:340-373). Requests originate in `XmppConnection` (XmppConnection.kt:238-283, the `ColibriRequest` data class carries the IQ, delay stats, and a response callback). `Colibri2ConferenceHandler.hasPendingColibriRequests` reads queue state (colibri2/Colibri2ConferenceHandler.kt:72). Error text comes from `Colibri2Util.createConferenceNotFoundError` (colibri2/Colibri2Util.kt:31).

## Behavior notes

1. Capacity is `MAX_VALUE` (unbounded) with fail-fast ON (the literal `true` in the failfast position, ColibriQueue.kt:38 — same reading as AbstractEndpointMessageTransport.kt:40); processing runs on `TaskPools.IO_POOL` (ColibriQueue.kt:36-46).
2. `releasePacket` (the drain/drop path) distinguishes two cases by `isClosed`: after close (conference expiring) it answers `conference_not_found`; on a full-queue head drop (should not happen, unbounded) it answers `internal_server_error` ("Colibri queue full") (ColibriQueue.kt:63-75).
3. Responses are scheduled on `IO_POOL` because `close()` can run inside `Videobridge.expireConference()` while that holds the bridge-wide conference lock; the pool rejection fallback answers inline rather than leaving a request unanswered (ColibriQueue.kt:76-84).
4. `failConferenceNotFound` warns with the stanza id, increments `colibri_queue_expired_conference_requests`, records the total delay, and invokes the callback with the `conference_not_found` error, swallowing send failures (ColibriQueue.kt:94-108).
5. Metrics: `colibri_queue_dropped_packets` and `colibri_queue_exceptions` via the counting error handler, plus the global `QueueMetrics` counters (ColibriQueue.kt:110-136).
6. Ordering: the queue serializes all colibri2 requests for one conference; `hasPendingColibriRequests` lets the handler special-case create-while-create-pending (Conference.java:340; Colibri2ConferenceHandler.kt:72).

## Rust design

The conference's control task in `crates/bridge::conference` (R-xs-002): a `tokio::mpsc` (bounded, say 1024) of `ColibriRequest` handled in request order. The two upstream behaviors to keep exactly:

- Expire semantics: when the conference task finishes, remaining queued requests get `conference_not_found` replies through their `oneshot` reply channel (fact 2, R-fc-005). This is the jicofo-visible contract; do not drop silently.
- Never-unanswered invariant: every accepted request gets exactly one reply, error or result (facts 2-3). In the port this is "the reply channel is always used before drop", enforced by the task's shutdown path.
- No IO_POOL equivalence needed: replies are `send` on the XMPP connection's outbound half, no lock-order hazard (fact 3's lock is a Java-ism that the task model removes).
- Keep the three metric names byte-identical (fact 5).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): 1. Allocations: one queue entry per request; unavoidable. 2. Copies: none beyond the IQ. 3. Locks: upstream hops IO_POOL per request; the port's dedicated conference task removes the pool hop. 4. Syscalls: none (XMPP connection owns I/O). 5. At 10x: unbounded queue depth is the memory risk - a stuck handler grows the queue forever; the port should bound and report (docs/10 gate M5 join storm). 6. S3 applies.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Dedicated per-conference control task instead of a shared pool hop | Ordered handling without cross-thread hops per request | low | Checklist item 3 (docs/10#2 S3): upstream already serializes per conference; a task makes the serialization native |
| Bound the queue (e.g. 1024) with an overload metric | Caps memory under a stuck-handler failure; visible backpressure | medium | Checklist item 5: upstream's MAX_VALUE queue grows without limit (fact 1); a bound changes behavior only in the already-broken case, and must reply internal_server_error like fact 2's full-queue path |

## Tests and fixtures

No dedicated upstream unit test (behavior is exercised through conference/expire tests; no dedicated ColibriQueueTest exists — verified by grep of the test tree). Port tests: request answered after close with `conference_not_found` (fact 2), full-queue `internal_server_error` path (fact 2), every-request-answered invariant (facts 2-3). Fixtures: reuse the Colibri2Util record's `conference_not_found` error fixture; none new.

## Open questions

1. The `Clock.systemUTC()` TODO comment says using the Videobridge clock breaks tests (ColibriQueue.kt:42-43); no port impact, but note the delay-stats clock source when porting `colibriDelayStats` (XmppConnection record scope). resolved: noted — no port impact; the delay-stats clock source is an XmppConnection-record concern (see analysis/records/jitsi-videobridge/jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/XmppConnection.md, corpus complete).
