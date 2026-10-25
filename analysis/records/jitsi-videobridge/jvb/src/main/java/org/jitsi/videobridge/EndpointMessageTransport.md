---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/EndpointMessageTransport.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/EndpointMessageTransport.java
lang: java
loc: 601
kind: source
priority: 1
target: bridge
subsystem: control.bridgechannel
status: done
decision: port
risk: medium
requirements: [R-mx-005, R-mx-006]
touchpoints: ["colibri websocket JSON", "ServerHello", "EndpointMessage", "EndpointStats", "LastNMessage", "ReceiverVideoConstraints", "ReceiverAudioSubscription", "SourceVideoTypeMessage", "ClientHello"]
rust_crates: [tokio, serde_json, tracing]
perf_items: 2
tests_to_port:
  - "jvb/src/test/kotlin/org/jitsi/videobridge/EndpointMessageTransportTests.kt"
fixtures_needed: ["colibri/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpointMessageTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/message/BridgeChannelMessage.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/websocket/ColibriWebSocket.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/websocket/ColibriWebSocketServlet.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/DataChannel.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/DataChannelStack.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelStringMessage.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/EndpointMessageTransport.java]]"
  - "[[lib-jitsi-meet:modules/RTC/BridgeChannel.ts]]"
---
## Purpose

The per-endpoint colibri "bridge channel": it accepts `BridgeChannelMessage` JSON from a client over either a WebSocket or a WebRTC data channel, dispatches typed handlers, and sends bridge-to-client messages over whichever channel is currently active. It is the bridge end of the wire protocol documented in [[lib-jitsi-meet:modules/RTC/BridgeChannel.ts]].

## In the system

Each `Endpoint` constructs exactly one and forwards `sendMessage` to it (Endpoint.kt:283-288, 635). It extends `AbstractEndpointMessageTransport`, which owns the 50-slot incoming message queue, JSON parsing, and per-type receive counters (AbstractEndpointMessageTransport.kt:38-54, 67-77). WebSocket lifecycle events come from `ColibriWebSocket` ([jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/websocket/ColibriWebSocket.java]); data channel messages from `DataChannel` via the `DataChannelStack`. The conference is wired in as the `EndpointMessageTransportEventHandler` to hear first-connect events (Conference.java:1228-1245). Message parsing and the `colibriClass` type registry live in `BridgeChannelMessage.kt` — this record links them and does not re-derive the schema.

## Behavior notes

1. Two transports, one logical channel. The "active" channel is: the WebSocket if it was last to receive data; else the data channel if ready; else the WebSocket if present; else null and outgoing messages are dropped (counted) (EndpointMessageTransport.java:263-267, 278-307, 246-261).
2. `webSocketConnected` closes any previous WebSocket ("replaced"), stores the new one, marks it last-active, and immediately sends `ServerHello` (320-347). The version string is included only when `announceVersion` config is on (349-359).
3. `webSocketClosed` clears state only for the current socket, and counts 1000/1001/1005 as normal closes (365-386).
4. Data channel is held in a `WeakReference`; `setDataChannel` rejects re-setting the same channel or overwriting a previous one with an `Error` (70, 443-469). The ready-callback is installed before the readiness check to avoid a lost wakeup (449-455).
5. Incoming messages: `onMessage` parses JSON and enqueues; the queue handler calls the typed handler and sends any returned reply on the same source channel (AbstractEndpointMessageTransport.kt:38-54, 67-77). Only `DataChannelStringMessage` is handled; binary data channel messages are ignored (230-240).
6. Handler behavior:
   - `clientHello` replies with `ServerHello` on the same transport (112-121).
   - `videoType` is converted to `sourceVideoType` with the source name derived from the legacy endpoint id (123-132).
   - `sourceVideoType` stores the video type on the endpoint and forwards the message to all relays (134-160).
   - `receiverAudioSubscription` applies it to the conference's `AudioSubscriptionManager` (162-176).
   - `lastN` sets the endpoint's LastN (498-504); `receiverVideoConstraints` applies allocation settings (484-490).
   - `endpointMessage` refuses visitors, overwrites `from` with the endpoint id "to prevent spoofing", then broadcasts (excluding self, including relays) or routes 1:1 to the target endpoint or its relay (512-565).
   - `endpointStats` also overwrites `from`, refuses visitors, and forwards only to endpoints that `wantsStatsFrom` the sender, plus relays (573-600).
7. Outgoing: `sendMessage(dst, msg)` serializes `message.toJson()` on the calling thread into the WebSocket or data channel, with per-transport sent counters (189-227). Per-type send counts feed the debug state (471-482).
8. `close` (endpoint expiry) closes the WebSocket with SHUTDOWN/"endpoint closed" (402-419).

## Rust design

- One `BridgeChannel` task per endpoint. Inbound: a single `mpsc` consumer that parses `colibriClass` JSON (typed `serde` enums generated from `crates/protocol`, per docs/07 section 3) and calls handler logic; replies carry the original source handle so the response rides the same transport (fact 5).
- Transports: an enum `Channel { Ws(WsHandle), DataChannel(DcHandle) }` replacing the `Object`-typed dst and the WeakReference (facts 1, 4). Upstream's last-active heuristic ports verbatim: two `Option<Channel>` slots plus a `ws_last_active: bool`.
- The spoofing guard (fact 6) is structural: the handler sets `from` from task state, never from the payload.
- WebSocket replacement (fact 2) closes the old session first, then swaps; this is a `Mutex<Option<WsHandle>>`.
- Outgoing drops when no channel exists are counted in the same metric name for parity (fact 1).
- JSON: `serde_json` first for correctness; S6 (`simd-json`) only for the fixed `colibriClass` set if profiles justify it (docs/10-performance-playbook.md#2).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Parse once into typed messages with a borrowed `colibriClass` dispatch (no intermediate `Value`) | One allocation chain per control message removed | low | Checklist 1-2: every inbound message is parsed; permessage-deflate (M6) does not remove parse cost |
| Serialize once: `toJson` currently builds a Jackson tree then a string on every send; use `serde::Serialize` straight to bytes, behind a lazy-trace guard | One tree build per sent message removed | low | Checklist 1: dominant-speaker churn and stats broadcasts multiply this across endpoints |

At 10x scale what breaks first is the 50-slot bounded incoming queue (AbstractEndpointMessageTransport.kt:38-39): a stalled handler applies backpressure to the WebSocket reader. Keep the bound and the drop counter (docs/10#2 S3).

## Tests and fixtures

No upstream test file exists for this class; that is the written reason for empty `tests_to_port`. Acceptance is via the WebSocket/colibri message fixtures shared with the BridgeChannelMessage and lib-jitsi-meet BridgeChannel records.

Port `EndpointMessageTransportTests.kt` (active-transport selection, message routing, spoofing overwrite). Fixtures (`colibri/`): sample `ServerHello`, `EndpointMessage` (broadcast and 1:1), `EndpointStats`, and `ReceiverVideoConstraints` JSON strings captured from lib-jitsi-meet, so parse/serialize parity is checkable against the client side ([[lib-jitsi-meet:modules/RTC/BridgeChannel.ts]]).

## Open questions

1. Whether the dropped-message counter (`numOutgoingMessagesDropped`) is surfaced anywhere clients can see or only in debug state. resolved: debug only — the counter appears solely in the transport's `debugState` (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/EndpointMessageTransport.java:475; the relay twin at RelayMessageTransport.kt:419) and nowhere in VideobridgeStatistics or `/colibri/stats` (grep of jvb/src/main).
2. Binary data channel support is silently absent (fact 5). Confirm no client uses it before dropping the code path entirely. resolved: confirmed — lib-jitsi-meet's BridgeChannel sends only `JSON.stringify` strings and types received messages as strings (reference/lib-jitsi-meet/modules/RTC/BridgeChannel.ts:334, 507; no binary usage in modules/RTC), so the Rust port can drop the binary path.
