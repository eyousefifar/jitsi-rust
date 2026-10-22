---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/TransportConfig.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/TransportConfig.kt
lang: kt
kind: source
loc: 27
priority: 1
target: bridge
subsystem: control.config
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/TransportConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayEndpointSender.kt]]"
---

## Purpose

Holds one setting: `videobridge.transport.send.queue-size`, the capacity of the outgoing packet queues for endpoints and relays.

## In the system

`Endpoint` sizes its outgoing SRTP `PacketInfoQueue` with it (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:223-228) and its incoming SCTP data-channel queue (Endpoint.kt:236-240). `Relay` uses it for the same two queues on the relay path (relay/Relay.kt:326-341). This queue capacity shapes the backpressure of the media send path ([R-mx-006], docs/10-performance-playbook.md#2 S3).

## Behavior notes

1. `queueSize` reads `videobridge.transport.send.queue-size`, default 1024 (TransportConfig.kt:25; reference.conf:355).
2. It is a companion `@JvmStatic val` delegate: one read per process, cached forever (TransportConfig.kt:24-26).
3. The same value applies to four distinct queues: endpoint outgoing SRTP, endpoint incoming data-channel messages, relay outgoing, and relay incoming (Endpoint.kt:225, 237; Relay.kt:328, 340).

## Rust design

One constant in the bridge config struct: `transport_send_queue_size: usize`, default 1024. In the Rust port this sizes the bounded `tokio::mpsc` channels between the IO task and the endpoint processing task (docs/07 section 4 items 1-2). The port may split endpoint and relay capacities later, but ships the single upstream value first so behavior matches. Channel bounds shape backpressure (docs/10#2 S3), so this value is load-bearing for latency under load.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | One constant. The tuning itself belongs in the queue records, not here (docs/10-performance-playbook.md#5) |

## Tests and fixtures

No upstream test targets this file (worklist has no `test_of` entry; unverified beyond the worklist). The port test asserts the 1024 default loads. No fixture.

## Open questions

- None.
