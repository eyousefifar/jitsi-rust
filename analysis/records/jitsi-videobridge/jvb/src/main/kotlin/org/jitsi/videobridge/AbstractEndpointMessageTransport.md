---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpointMessageTransport.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpointMessageTransport.kt
lang: kt
loc: 125
kind: source
priority: 1
target: bridge
subsystem: control.endpoint
status: done
decision: port
risk: medium
requirements: [R-mx-006, R-mx-009]
touchpoints: ["bridge-channel-json"]
rust_crates: [tokio, serde_json, tracing]
perf_items: 2
tests_to_port: []
fixtures_needed: ["bridge-channel/sample-messages.json"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/EndpointMessageTransport.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayMessageTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/message/BridgeChannelMessage.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpointMessageTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/websocket/ColibriWebSocket.java]]"
---
## Purpose

Base class for an endpoint's bridge-channel message transport. It parses incoming JSON into `BridgeChannelMessage`s, serializes incoming messages through a bounded per-endpoint queue, dispatches them to `MessageHandler`, and sends responses back over the concrete channel (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpointMessageTransport.kt:32-77).

## In the system

Two concrete transports extend it: `EndpointMessageTransport` (WebSocket plus data channel; java file, own record pending) and `RelayMessageTransport` (bridge-to-bridge, relay/RelayMessageTransport.kt). The WebSocket side feeds it from `ColibriWebSocket` message callbacks (websocket/ColibriWebSocket.md). Parsing delegates to `BridgeChannelMessage.parse` and dispatch to `MessageHandler.handleMessage` (message/BridgeChannelMessage.kt:126+). `Endpoint` wires this transport into the endpoint object (`messageTransport`, AbstractEndpoint.kt:172-173).

## Behavior notes

1. The incoming queue holds 50 `MessageAndSource` items, fails fast when full (`failfast=true`), and is named `bridge-channel-message-incoming-queue` (AbstractEndpointMessageTransport.kt:38-54, 105).
2. Queue processing: `handleMessage(message)` runs on `TaskPools.IO_POOL`; a non-null return is sent back to the same source; exceptions are logged, never propagated; the handler always returns true (keep the item) (AbstractEndpointMessageTransport.kt:42-51).
3. `onMessage` parses once; a parse failure logs a warning with the raw string and drops the message (AbstractEndpointMessageTransport.kt:67-77). The debug log prints the full raw message (line 75).
4. `sendMessage` has two forms: the no-destination form is the concrete channel send; the two-arg form (used for queue responses) only logs at debug in the base class (AbstractEndpointMessageTransport.kt:82-84).
5. `isConnected` is abstract; `notifyTransportChannelConnected` is the ready hook that `EndpointMessageTransport` overrides to fire the endpoint-connected event (AbstractEndpointMessageTransport.kt:36, 56-59, 98-100).
6. Queue error accounting: dropped items increment `endpoint_receive_message_queue_dropped_packets` and `QueueMetrics.droppedPackets`; handler exceptions increment the exceptions metrics (AbstractEndpointMessageTransport.kt:104-123).
7. `debugState` emits `received_counts` from `MessageHandler` counters (AbstractEndpointMessageTransport.kt:88-93).
8. `close()` is a no-op default; concrete transports close their channels (AbstractEndpointMessageTransport.kt:86).

## Rust design

The endpoint's message-transport half of the endpoint task (R-mx-006, R-mx-009). In Rust this base class collapses into the endpoint task's control-message branch:

- `on_message` becomes: read the WebSocket/data-channel frame, `serde_json`-decode into the `BridgeChannelMessage` enum (crates/protocol bridge-channel model), then `endpoint_tx.send(msg).await`. The bounded queue maps to a `tokio::mpsc::channel(50)` with `try_send` for fail-fast parity (fact 1), incrementing the same-named counter on `Full`.
- Handling runs inside the endpoint task, so handler responses are `tx.send(response)` on the transport out-queue directly (fact 2's "same source" reply is preserved because the port keeps the source tag in the queued item).
- The `MessageHandler` visitor becomes a `match` over the enum returning `Option<BridgeChannelMessage>` (message record owns the dispatch table).
- Counter names stay identical (`endpoint_receive_message_queue_dropped_packets`, `endpoint_receive_message_queue_exceptions`) because dashboards read them (fact 6).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): 1. Allocations: one parsed message per incoming message; unavoidable, but S6 says use a typed decoder, not generic `serde_json` value churn. 2. Copies: the debug log at line 75 builds a string per message even when disabled in Kotlin (lazy in the port with `tracing`). 3. Locks: none here; the IO_POOL hop per message is a thread hop the port removes (handler runs on the endpoint task). 4. Syscalls: none of its own. 5. At 10x: 100+ endpoints x message bursts; the 50-slot fail-fast queue is the backpressure knob - keep the bound. 6. S3 (channel handoff) and S6 (typed decode) apply.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Handle messages on the endpoint task instead of dispatching to a shared IO pool | Removes a pool hop and its wakeup per message; handler state stays local | low | Checklist item 3 (docs/10#2 S3): upstream hops IO_POOL per message (fact 2); endpoint-task execution gives the same ordering with fewer context switches |
| Typed enum decode (no intermediate `JsonNode`) | One allocation path instead of tree-then-convert | low | docs/10#2 S6: the `colibriClass` message set is fixed; keep `serde` types as the schema source |

## Tests and fixtures

No dedicated upstream unit test for this base class (its behavior is exercised by endpoint message tests; no dedicated suite exists — verified by grep of the test tree). Required fixture: `bridge-channel/sample-messages.json` capturing one message of each `colibriClass` (the parse surface), reused by the BridgeChannelMessage record's tests. Port tests: parse-failure drop (fact 3), fail-fast queue drop accounting (facts 1, 6), response routing (fact 2).

## Open questions

1. The two-arg `sendMessage(dst, msg)` logs but does not send in the base class (fact 4); confirm `EndpointMessageTransport` overrides it to route by source (WebSocket vs data channel). resolved: confirmed — `EndpointMessageTransport.sendMessage(Object dst, BridgeChannelMessage)` calls super (the base's log) then dispatches on dst type to `sendMessage(ColibriWebSocket)` or `sendMessage(DataChannel)` (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/EndpointMessageTransport.java:189-210); see analysis/records/jitsi-videobridge/jvb/src/main/java/org/jitsi/videobridge/EndpointMessageTransport.md (corpus complete).
