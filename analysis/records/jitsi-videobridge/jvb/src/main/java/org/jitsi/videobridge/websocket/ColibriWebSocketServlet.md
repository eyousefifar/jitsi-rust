---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/websocket/ColibriWebSocketServlet.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/websocket/ColibriWebSocketServlet.java
lang: java
loc: 234
kind: source
priority: 0
target: bridge
subsystem: control.colibri2
status: done
decision: port
risk: medium
requirements: [R-mx-005]
touchpoints: ["colibri-ws", "colibri-relay-ws"]
rust_crates: [tokio, axum, tokio-tungstenite, tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: ["colibri2/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/websocket/ColibriWebSocket.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketService.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketPassword.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/config/WebsocketServiceConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayMessageTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/EndpointMessageTransport.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
---
## Purpose

The Jetty WebSocket upgrade handler for the colibri bridge channel. It validates the URL path (`/colibri-ws/{server-id}/{conf-id}/{endpoint-id}` or `/colibri-relay-ws/{server-id}/{conf-id}/{relay-id}`), checks the password, resolves the endpoint or relay, and returns a connected `ColibriWebSocket` wired to that target's message transport. It implements the server side of R-mx-005 (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/websocket/ColibriWebSocketServlet.java:95-214).

## In the system

`ColibriWebSocketService.registerServlet` mounts one servlet instance at both `/colibri-ws/*` and `/colibri-relay-ws/*` when websockets are enabled (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketService.kt:82-90; path constants at ColibriWebSocketService.kt:104, 109, 116, 121). The same service builds the advertised URLs, `wss://host/colibri-ws/{server-id}/{conf-id}/{endpoint-id}?pwd={pwd}` and the relay variant, which the focus relays to clients and peer bridges through the Colibri2 transport (ColibriWebSocketService.kt:67-79; docs/02-media-plane.md#7; docs/04-protocol-reference.md#6). The advertised URL reaches clients via the Colibri2 transport the jicofo client manages (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt:574-611); the client or peer bridge then opens this servlet's path (docs/03-control-plane.md#3 step 13).

Authentication delegates to `Endpoint.acceptWebSocket` and `Relay.acceptWebSocket`, both plain equality checks on the stored WebSocket password, which equals the ICE pwd (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:756-760; jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt:896-900). Connection events then flow through the `ColibriWebSocket` into `EndpointMessageTransport` or `RelayMessageTransport`.

## Behavior notes

1. `configure` sets the idle timeout from `videobridge.websockets.idle-timeout` (default 60 s) and wraps socket creation so an `IOException` becomes HTTP 500 (ColibriWebSocketServlet.java:68-88; jvb/src/main/resources/reference.conf:284-285).
2. Accepted path shapes, from the upstream comment: `/colibri-ws/server-id/conf-id/endpoint-id?pwd=password` or `/colibri-relay-ws/server-id/conf-id/relay-id?pwd=password`; the password is always in the query (ColibriWebSocketServlet.java:100-103).
3. A null path, a path under neither prefix, or fewer than three path segments after the prefix gets a 404 with "invalid path" (ColibriWebSocketServlet.java:104-139).
4. A server-ID mismatch gets 404 with "server ID mismatch" and a warn log; the server ID compares against the configured `videobridge.websockets.server-id` (default "default-id") (ColibriWebSocketServlet.java:141-148; reference.conf:275-276).
5. All authentication failures — nonexistent conference, nonexistent relay or endpoint, wrong password — return the identical 403 "authentication failed". The sameness is intentional, to avoid leaking which IDs exist (ColibriWebSocketServlet.java:150-160, 164-203).
6. The relay branch resolves `conference.getRelay(ids[2])` and the endpoint branch `conference.getLocalEndpoint(ids[2])`; only local endpoints are reachable, not remote ones (ColibriWebSocketServlet.java:164-203).
7. `getPwd` parses only the exact prefix `pwd=` from the raw query and returns the remainder verbatim; anything else, including additional parameters, yields null and therefore auth failure (ColibriWebSocketServlet.java:216-233).
8. When `videobridge.websockets.enable-compression` is false (default true), every negotiated `permessage-deflate` extension is stripped from the response before the upgrade completes (ColibriWebSocketServlet.java:205-211; reference.conf:276-277).
9. On success the servlet returns one `ColibriWebSocket` identified by `ids[2]`, with the target's `EventHandler` — the relay's or endpoint's message transport (ColibriWebSocketServlet.java:213; RelayMessageTransport.kt:59).

## Rust design

An `axum` route pair `/colibri-ws/*path` and `/colibri-relay-ws/*path` with `axum::extract::ws::WebSocketUpgrade`. The handler ports `createWebSocket` as a pure function `fn resolve(path: &str, query: &str) -> Result<(TargetKind, EventHandlerAddr), Rejection>` followed by the upgrade, so the routing rules unit-test without a socket.

Rejection mapping must stay byte-identical for stock clients: 404 `invalid path`, 404 `server ID mismatch`, 403 `authentication failed` with the shared message for every auth failure (fact 5). Keep the anti-enumeration property deliberately. The idle timeout maps to tokio-tungstenite's read timeout or a select-arm on silence; the config default stays 60 s.

The compression negotiation maps to permessage-deflate support in the tungstenite layer behind the same config flag (default on, fact 8). Note docs/10 M6: measure whether deflate pays on this small-JSON channel before spending CPU on it.

Threading: the handler resolves the target through the shared `Videobridge` registry (a `Arc<RwLock<HashMap>>` or sharded map), sends its identity to the endpoint/relay task, and spawns the `ColibriWebSocket` actor (see the ColibriWebSocket record). No servlet-wide state exists; the Rust type is stateless besides `server_id: String` and the bridge handle, matching upstream fields (ColibriWebSocketServlet.java:49-63).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per connection: upstream allocates one servlet request path parse and one `ColibriWebSocket` per upgrade (ColibriWebSocketServlet.java:95-214). Per-connection, not per-message; negligible.
2. Copies: none beyond the HTTP path string.
3. Locks: conference and endpoint lookups take the conference registry's locks per connection only (ColibriWebSocketServlet.java:153, 166, 186). Not hot.
4. Syscalls: the HTTP upgrade itself; unavoidable and per-connection.
5. At 10x scale: a join storm opens hundreds of sockets in a second; the work per upgrade is two map lookups and one string compare. The JSON message decode that follows is the real cost and lives in the message-transport records (S6 applies there, not here).
6. Techniques: S6's typed decoder is downstream; M6 (compression measurement) is the only item this file controls.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Parse the path with a fixed 3-segment split instead of generic split/regex | Keeps per-upgrade cost at a handful of compares | low | Checklist item 1: the path grammar is fixed by spec (ColibriWebSocketServlet.java:100-103); generic parsing is wasted work at join-storm rates |

## Tests and fixtures

No upstream unit test exists (`jvb/src/test` has no ColibriWebSocketServlet test — verified by grep of the test tree). Acceptance tests to write: (a) each rejection case maps to the exact status and message (facts 3-5, 7); (b) endpoint and relay paths resolve the right transport; (c) permessage-deflate stripped when disabled. Fixture `colibri2/`: a captured colibri-ws HTTP upgrade request (path, `pwd` query, negotiated extensions) and its 101 response, plus one 403 failure response — this is also the gate for the risk: medium (auth semantics must match stock clients).

## Open questions

1. Whether stock clients ever append extra query parameters after `pwd=`, which upstream's `getPwd` would reject (fact 7); the port must decide whether to parse a real query string or copy the naive prefix rule. resolved: stock lib-jitsi-meet appends nothing — it connects with the bridge-advertised URL verbatim (`new WebSocket(this._wsUrl)`, reference/lib-jitsi-meet/modules/RTC/BridgeChannel.ts:114; the URL is taken unchanged from the offer's web-socket transport element, JitsiConference.ts:1743-1760), so the naive `?pwd=` prefix rule is safe for stock clients; a real query-string parser would only matter for non-stock clients.
2. Whether the `colibri-relay-ws` peer ever relies on compression being on by default. blocked: needs a two-bridge colibri-relay-ws capture during the Octo/relay cascade port — no capture exists.
