---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/QueueStats.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/stats/QueueStats.kt
lang: kt
loc: 75
kind: source
priority: 1
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-010]
touchpoints: []
rust_crates: [serde_json]
perf_items: 0
tests_to_port: []
fixtures_needed: ["stats/queue-stats.json"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpointMessageTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayEndpointSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/debug/Debug.java]]"
---

## Purpose

A read-time snapshot of every named packet queue on the bridge: queue statistics from `QueueStatistics` plus the drop/exception counters of each queue's error handler (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/QueueStats.kt:30-58). It is the debugging view that answers "which queue is dropping".

## In the system

Only the REST debug page consumes it (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/debug/Debug.java:384). The seven sources: the endpoint SRTP send queue counter (Endpoint.kt:1194), Relay and RelayEndpointSender counters, the transceiver receive/send queues, the colibri IQ queue, and the incoming message transport queue keyed by `AbstractEndpointMessageTransport.INCOMING_MESSAGE_QUEUE_ID` (QueueStats.kt:33-57).

## Behavior notes

1. Names are fixed keys in the JSON: `srtp_send_queue`, `relay_srtp_send_queue`, `relay_endpoint_sender_srtp_send_queue`, `rtp_receiver_queue`, `rtp_sender_queue`, `colibri_queue`, plus the message-transport queue under its id string (QueueStats.kt:33-57).
2. A section is omitted when the queue has no statistics; the error-handler fields `dropped_packets`/`exceptions` are merged in when a handler exists (60-74). `colibri_queue` is copied raw with no handler merge (53).
3. Everything is computed on call: the function walks global registries; nothing is cached (32-58).

## Rust design

A `queue_stats() -> JsonValue` function iterating the bridge's queue registry. In the Rust port, queues are the bounded mpsc channels of the endpoint/relay tasks (R-mx-006); each registers a `QueueId` with depth/dropped/exception counters in a global dashmap. Keep the exact key names so the debug tooling and any operator scripts stay compatible. No locks held while reading individual counters (atomics).

## Performance opportunities

none applies. Called only from the debug endpoint on demand.

## Tests and fixtures

No upstream unit test. Acceptance: a unit test registering fake queue stats and asserting the merged JSON, including the omitted-section rule. Fixture `stats/queue-stats.json` as the golden shape.

## Open questions

none.
