---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayMessageTransport.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayMessageTransport.kt
lang: kt
loc: 523
kind: source
priority: 1
target: bridge
subsystem: control.relay
status: done
decision: port
risk: medium
requirements: [R-mx-005, R-mx-009]
touchpoints: [colibri-relay-ws, "BridgeChannelMessage JSON", SCTP datachannel]
rust_crates: [tokio, tokio-tungstenite, serde_json]
perf_items: 2
tests_to_port: []
fixtures_needed: ["relay/", "colibri2/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpointMessageTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/VersionConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/websocket/ColibriWebSocket.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketService.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/config/WebsocketServiceConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/EndpointMessageTransport.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayMessageTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/DataChannel.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/DataChannelStack.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelStringMessage.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/message/BridgeChannelMessage.kt]]"
---
## Purpose

The bridge-channel client for one [[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]: sends and receives the JSON `BridgeChannelMessage` catalog over `colibri-relay-ws` WebSocket or a WebRTC data channel (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayMessageTransport.kt:50-59). It mirrors `EndpointMessageTransport` but for bridge-to-bridge traffic, and it is the WebSocket *client* side of the pair (the peer bridge serves the URL).

## In the system

Constructed once per relay (Relay.kt:303-307). `Relay.setTransportInfo` dials the URL the peer advertised (Relay.kt:542-543); `Relay.describeTransport` reads `isActive` to decide whether this side advertises URLs (Relay.kt:555-577). The server-side peer is the `colibri-relay-ws` servlet of [[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketService.kt]] (URL shape `wss://<host>/colibri-relay-ws/<server-id>/<conf-id>/<relay-id>?pwd=...`, ColibriWebSocketService.kt:78, 109); the jicofo side that decides which bridge dials is [[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]] (relay-cascade split, its facts 12-14). Incoming media-plane-independent messages follow the catalog of docs/02-media-plane.md#7.

## Behavior notes

1. Dual transport with last-active preference: `getActiveTransportChannel` returns the WebSocket if it was last active, else the data channel if ready, else the WebSocket if present (RelayMessageTransport.kt:271-293). Outbound sends drop with a counter when neither is available (RelayMessageTransport.kt:245-254).
2. The WebSocket is a Jetty client; a single static `WebSocketClient` serves all relays, with idle timeout from `WebsocketServiceConfig.config.idleTimeout` (RelayMessageTransport.kt:509-516). `connectToWebsocket` re-dials when the URL changes and warns on a possible leak when reconnecting with a live socket (RelayMessageTransport.kt:94-117).
3. Reconnect policy: on close, always `doConnect()` again unless the code is 1001 with reason `relay_closed` (the remote bridge expired the relay deliberately) (RelayMessageTransport.kt:335-356, 520-522). On connect, an existing socket is replaced with a normal close and a `ServerHello` is sent (RelayMessageTransport.kt:304-324).
4. `ClientHello` gets a `ServerHello` reply on the same channel; `serverHello` compares the peer bridge version and logs, without failing (RelayMessageTransport.kt:129-149). Version announcement respects `VersionConfig.announceVersion` (RelayMessageTransport.kt:326-330).
5. Message handling is the relay-specific subset: `addReceiver` resolves the source owner in the conference and calls `ep.addReceiver` (RelayMessageTransport.kt:157-166); `sourceVideoType` updates the relayed endpoint and forwards to other meshes (RelayMessageTransport.kt:173-192); `videoType` (no endpoint id) is unexpected on a relay channel (RelayMessageTransport.kt:168-171).
6. `endpointMessage` and `endpointStats` trust the `from` field "because it comes from another bridge": broadcasts go to `conference.sendMessageFromRelay(..., true, meshId)`; 1:1 messages go straight to the local endpoint without relay fan-out (RelayMessageTransport.kt:432-458). `endpointStats` fans out to local endpoints that want stats and to other-mesh relays (RelayMessageTransport.kt:466-485). `endpointConnectionStatus` and `syntheticSourceSendingChange` broadcast the same way (RelayMessageTransport.kt:487-507).
7. The data channel is held in a `WeakReference`; setting it twice throws (RelayMessageTransport.kt:82, 395-414). SCTP side wiring is `Relay.SctpCallbacks` -> `messageTransport.setDataChannel` (Relay.kt:1197-1223).
8. Counters: per-type sent counts (debug), dropped outgoing messages, and the global colibri/datachannel message metrics (RelayMessageTransport.kt:84-89, 219-232, 381-389).

## Rust design

One `RelayMessageTransport` task per relay: a `tokio::select!` loop owning the WebSocket connection (tokio-tungstenite) and an optional data-channel handle, with a bounded mpsc for outbound messages. State: `url: Option<Url>`, `last_active: enum {Ws, Dc}`, reconnect backoff matching fact 3 (no backoff upstream — reconnect immediately; keep that, the peer dials back fast). The message dispatch is a match on `BridgeChannelMessage` variants (crates/protocol), with the relay-specific subset of fact 5-6 and everything else logged as unexpected (fact via `unhandledMessage`, RelayMessageTransport.kt:194-196). Reconnection uses the static client semantics as one shared `tokio-tungstenite` connector. The close-code 1001 + `relay_closed` guard must be exact, or relay expiry causes a reconnect storm.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per message: one JSON string per sent message (`message.toJson()`, RelayMessageTransport.kt:220, 230). Control messages only; acceptable.
2. Copies: JSON text copied once per hop (serialize + socket write). Can be one with `serde_json::to_writer` into the socket buffer.
3. Locks per item: `webSocketSyncRoot` per connect/close event, not per message (RelayMessageTransport.kt:113-115, 305-318). Fine.
4. Syscalls: socket writes go through Jetty; the port batches nothing (messages are small and rare).
5. At 10x scale: one WebSocket per relay link dominates sockets, not CPU. What breaks first is the reconnect storm after a peer restart without the 1001/`relay_closed` guard.
6. Applied: none of S1-S8 directly; S6 (avoid serde_json) is marginal here because relay control traffic is low-rate. Said so, per M6 discipline.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Serialize messages straight into the write buffer (`serde_json::to_writer`) | One string allocation per message removed | low | Checklist item 1-2: trivial change, no semantic change; only worth it if profiling shows it |
| Reconnect jitter/backoff on abnormal closes | Avoids synchronized reconnect storms across many relays after a peer restart | low | Checklist item 5: upstream reconnects immediately (RelayMessageTransport.kt:351-355); N relays to one restarted peer all dial at once |

## Tests and fixtures

No upstream unit test. Fixtures under `relay/`: a `colibri-relay-ws` session trace (ClientHello/ServerHello, SourceVideoType, EndpointMessage, EndpointStats, connection-status), a close 1001 + `relay_closed` exchange, and the URL/password shapes from the [[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketService.kt]] record. The wire-compatible gate is that the JSON message set matches docs/04-protocol-reference.md#6.

## Open questions

1. Does the relay channel ever receive `EndpointStats`-style messages before any endpoint exists locally, and should they be dropped silently? The code warns and returns null (RelayMessageTransport.kt:477-480). Resolve against the jicofo sender side when porting message routing. resolved: the code's own behavior is the contract: unknown-endpoint messages warn and drop (fact in record); the port keeps the drop — no silent-queue semantics exist upstream
