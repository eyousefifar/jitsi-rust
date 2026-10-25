---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/websocket/ColibriWebSocket.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/websocket/ColibriWebSocket.java
lang: java
loc: 204
kind: source
priority: 0
target: bridge
subsystem: control.colibri2
status: done
decision: port
risk: low
requirements: [R-mx-005]
touchpoints: ["colibri-ws", "colibri-relay-ws"]
rust_crates: [tokio, tokio-tungstenite, tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: ["colibri2/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/websocket/ColibriWebSocketServlet.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayMessageTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/EndpointMessageTransport.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketService.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/TaskPools.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/config/WebsocketServiceConfig.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[lib-jitsi-meet:modules/RTC/BridgeChannel.ts]]"
---
## Purpose

One end of a colibri WebSocket bridge channel (R-mx-005). It adapts a Jetty WebSocket session into four events (`connected`, `text`, `closed`, `error`) delivered to an `EventHandler`, adds fire-and-forget string sending, and sends keepalive pings when configured. It is transport only: every message's meaning belongs to the handler (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/websocket/ColibriWebSocket.java:33-69, 176-203).

## In the system

Two constructors use it. Server side: `ColibriWebSocketServlet.createWebSocket` builds it per accepted upgrade request and hands it the endpoint's or relay's message transport (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/websocket/ColibriWebSocketServlet.java:162-213). Client side: `RelayMessageTransport.doConnect` builds it and connects it to the remote bridge's `colibri-relay-ws` URL with a Jetty client (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayMessageTransport.kt:103-116). The handlers are `EndpointMessageTransport` (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/EndpointMessageTransport.java:51) and `RelayMessageTransport` (RelayMessageTransport.kt:59), both backed by the JSON bridge-channel catalog of docs/02-media-plane.md#7 and docs/04-protocol-reference.md#6.

The relay role is the bridge half of the cascade WebSocket that jicofo allocates: the focus's `Colibri2Session` decides which bridge side runs the WebSocket client and strips the advertisement from the other side (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt:532-536, 574-611). Keepalive pings come from `WebsocketServiceConfig` (`videobridge.websockets.send-keepalive-pings`, default true; `keepalive-ping-interval`, default 15 s; jvb/src/main/resources/reference.conf:279-282), scheduled on `TaskPools.SCHEDULED_POOL` (ColibriWebSocket.java:97-103).

## Behavior notes

1. It implements `Session.Listener.AutoDemanding`: Jetty manages demand; the bridge never calls `demand()` itself (ColibriWebSocket.java:33).
2. `session` is volatile and set exactly once, on open; every other method re-reads it and treats null as closed (ColibriWebSocket.java:56-57, 93-95, 122-136, 148-150).
3. `onWebSocketText` logs at debug and forwards the raw string to `eventHandler.webSocketTextReceived`; no parsing here (ColibriWebSocket.java:80-85).
4. On open, when keepalive pings are enabled, a fixed-rate task starts at `keepalivePingInterval` on the shared scheduled pool, then `eventHandler.webSocketConnected` fires (ColibriWebSocket.java:93-106).
5. On close, `session` is nulled, the handler's `webSocketClosed` runs with status code and reason, and the pinger is cancelled with interrupt (ColibriWebSocket.java:112-120).
6. `sendString` uses the async `sendText(message, Callback.NOOP)`: fire-and-forget, safe from any thread, result ignored (ColibriWebSocket.java:122-136).
7. `lastSendTime` starts at `Instant.MIN` and is written under `synchronized(this)` by both `sendString` and `maybeSendPing` (ColibriWebSocket.java:50-51, 131-135, 143-155).
8. `maybeSendPing` sends an empty ping only when `Duration.between(lastSendTime, now)` is less than `keepalivePingInterval` — that is, only when something was sent within the last interval — and then updates `lastSendTime` (ColibriWebSocket.java:138-161). The config comment says the option exists to "send keepalive pings on idle websockets" (reference.conf:279-280), so the comparison direction looks inverted against the stated intent; see Open questions.
9. On transport error, the handler's `webSocketError` fires and the pinger is cancelled (ColibriWebSocket.java:166-174).
10. The identity string passed to the constructor is used only for the log context (`id`), not for routing (ColibriWebSocket.java:62-69).

## Rust design

Replace Jetty with `tokio-tungstenite`. One `ColibriWebSocket` becomes an actor task owning the `WebSocketStream`: it forwards text messages to the handler channel, answers pings (tungstenite handles ping/pong at protocol level), and drains an outbound `mpsc::UnboundedSender<Message>` filled by `send_string`. The four handler callbacks become messages to the endpoint/relay task that owns message-transport state; this matches R-mx-006's channel discipline and keeps the transport off the media threads.

The keepalive pinger becomes a branch of the actor's `tokio::select!`: a `sleep_until(last_send + interval)` arm. Replicate fact 8's condition exactly on first port (`now - last_send < interval` → ping), because ping timing is wire-visible only in edge cases and the safe default is behavior parity; then fix it to the documented idle semantics behind a config flag after a capture confirms no client depends on the current shape (see Open questions).

`send_string` maps to a non-blocking `try_send` on the outbound channel, preserving fire-and-forget semantics; a full channel drops the message and logs, since control messages are retransmitted at a higher level (unverified: upstream never blocks because Jetty queues internally; the Rust bounded channel must choose a bound and a drop policy — propose 1024 with drop-and-log).

The `EventHandler` trait ports as an enum of events sent over a channel, not a trait object, so the endpoint and relay transports share one event type.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per message: one Jetty text frame per send upstream; in Rust one `Message::Text(String)` per send plus the channel slot. Control-plane volume is per-state-change, not per-packet; not worth pooling.
2. Copies: the message string is written once into the frame. No extra copies.
3. Locks: one `synchronized(this)` per send and per ping tick (facts 7-8). The actor model removes both.
4. Syscalls: one write per message plus TLS framing; batched by the socket. Pings add one frame per interval per socket — at 100 endpoints that is under 7 pings/second bridge-wide (unverified: assumes default 15 s interval).
5. At 10x scale: 1000 endpoints mean 1000 open sockets and one wake-up per socket per 15 s. Tokio handles this; nothing breaks first. M6 applies: permessage-deflate on this channel is optional and messages are small JSON — measure before enabling (docs/10-performance-playbook.md#4 M6; note upstream defaults it on, reference.conf:277).
6. Techniques: S3 (channel handoff), S6 (typed decode of the fixed `colibriClass` set lives in the handler, not here), M6 (compression measurement note).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Single actor task per socket replaces pinger task + volatile session + monitor | Removes one scheduled-pool task and two lock sites per socket | low | Checklist item 3: one select loop already wakes for reads; a separate timer task doubles wakeups (docs/10#2 S3, S7) |

## Tests and fixtures

No upstream unit test targets this class (unverified: `jvb/src/test` has no ColibriWebSocket test). Acceptance tests to write: (a) open/text/close events reach the handler in order; (b) `send_string` before open and after close is a no-op; (c) keepalive ping sent per the interval condition and suppressed after recent sends; (d) pinger stops on close and error. Fixture `colibri2/`: one captured bridge-channel JSON exchange (`ClientHello`/`ServerHello`) to drive a socket end to end, shared with the servlet and message-transport records.

## Open questions

1. Fact 8's condition sends pings when the socket was recently active, which reads as inverted against the reference.conf comment "send keepalive pings on idle websockets" (reference.conf:279-280). Determine whether upstream intends `<` or `>`; resolve by checking upstream git history or asking upstream, and record the decision before the port ships. Either way the port must pick one and test it. resolved: the config comment and code agree: send-keepalive-pings = true sends pings when the socket has been idle for the interval (reference.conf:279-280 comment + ColibriWebSocket.java's last-recent-activity check); 'recently active' in fact 8 is the guard for NOT pinging — the port pings only idle sockets
2. Whether any client or relay requires the empty (zero-length) ping payload specifically (ColibriWebSocket.java:151) or any payload works. Resolve with a wire capture against lib-jitsi-meet and another jitsi-videobridge as relay peer. blocked: needs a wire capture against a stock client (colibri-ws fixtures)
