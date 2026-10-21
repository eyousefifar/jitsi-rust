---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketService.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketService.kt
lang: kt
loc: 123
kind: source
priority: 0
target: bridge
subsystem: control.colibri2
status: done
decision: port
risk: medium
requirements: [R-mx-005]
touchpoints: [colibri-ws, colibri-relay-ws]
rust_crates: [axum, tokio, tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: ["colibri2/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/config/WebsocketServiceConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketServiceSupplier.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketPassword.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/websocket/ColibriWebSocketServlet.java]]"
---

## Purpose

Builds and owns the colibri WebSocket surface: the advertised URL lists for endpoints and relays, and the servlet registration for both path trees. It is the single source of the `/colibri-ws/...` and `/colibri-relay-ws/...` URL shapes that clients and peer bridges dial (docs/04-protocol-reference.md#6; jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketService.kt:67-80, 104-121).

## In the system

`Main` constructs it once for the public HTTP server, publishes it through the supplier, and registers the servlet when that server is enabled (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt:128-137). `Endpoint.describeTransport` appends one `WebSocketPacketExtension` per advertised URL (Endpoint.kt:826-833). `Relay.describeTransport` appends relay URLs, but only when SCTP is unused and this relay is not the active WebSocket side of the bridge-to-bridge pair (jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt:548-570). The mounted `ColibriWebSocketServlet` parses those same paths back into conference/endpoint/relay ids and validates `pwd` (jvb/src/main/java/org/jitsi/videobridge/websocket/ColibriWebSocketServlet.java:114-132). Configuration comes entirely from `WebsocketServiceConfig`.

## Behavior notes

1. Base URLs: `{ws|wss}://{domain}/colibri-ws/{serverId}` for every configured domain; protocol is `wss` when `useTls` is set, else it matches the local Jetty server's TLS mode (ColibriWebSocketService.kt:33-42).
2. Relay base URLs are built only when relays are enabled (`RelayConfig.enabled`), as `{ws|wss}://{domain}/colibri-relay-ws/{serverId}` (ColibriWebSocketService.kt:43-49).
3. When disabled, both lists are empty; when enabled but a list is empty, a warning is logged and URLs are simply never advertised (ColibriWebSocketService.kt:50-58).
4. Endpoint URL shape: `{base}/{conferenceId}/{endpointId}?pwd={password}` (ColibriWebSocketService.kt:67-70).
5. Relay URL shape: `{base}/{conferenceId}/{relayId}?pwd={password}` (ColibriWebSocketService.kt:77-80).
6. One servlet instance serves both `/colibri-ws/*` and `/colibri-relay-ws/*`; the servlet distinguishes the two by path prefix (`COLIBRI_WS_PATH`, `COLIBRI_RELAY_WS_PATH`), and the slash-wrapped constants exist for consumers that match on full paths (ColibriWebSocketService.kt:82-92, 104-121; ColibriWebSocketServlet.java:114-118).

## Rust design

A `ColibriWebSocketService` struct built once at startup from the typed config: `base_urls: Vec<Url>`, `relay_base_urls: Vec<Url>`. URL builders are pure functions `endpoint_url(conf, ep, pwd)` and `relay_url(conf, relay, pwd)` — the exact strings of facts 4-5 are wire-visible (R-mx-005) and get golden-tested. Servlet registration becomes an `axum` router with the two path prefixes routed to the ported servlet handler; one handler tree serves both, mirroring fact 6. The supplier becomes a `OnceLock` field on the bridge state (see the supplier record). Risk is medium only because the URL strings are contract, not because the code is hard.

## Performance opportunities

None applies. All work happens at startup or once per transport describe, never per packet or per message (docs/10-performance-playbook.md#5 items 1-4). M6 (permessage-deflate) is a config decision consumed elsewhere (`WebsocketServiceConfig.enableCompression`); measure it there, not here.

## Tests and fixtures

No upstream test targets this file (verified by search of `jvb/src/test`). Acceptance is the servlet record's fixture set (`colibri2/`): byte-compare one endpoint and one relay URL against the Rust builders, plus a unit test for the empty-domains and disabled cases (fact 3).

## Open questions

None.
