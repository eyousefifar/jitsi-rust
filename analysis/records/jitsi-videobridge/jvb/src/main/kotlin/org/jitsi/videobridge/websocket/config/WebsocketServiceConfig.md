---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/config/WebsocketServiceConfig.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/websocket/config/WebsocketServiceConfig.kt
lang: kt
loc: 136
kind: source
priority: 0
target: bridge
subsystem: control.colibri2
status: done
decision: port
risk: low
requirements: [R-mx-005]
touchpoints: [colibri-ws, colibri-relay-ws]
rust_crates: [serde, tracing]
perf_items: 0
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/websocket/config/WebsocketServiceConfigTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketService.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/websocket/ColibriWebSocketServlet.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/websocket/ColibriWebSocket.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayMessageTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/export/Exporter.kt]]"
---

## Purpose

Typed configuration for the colibri WebSocket service: enable flag, advertised domains (endpoint and relay), TLS choice, compression, server id, keepalive pings, and idle timeout. It merges legacy `org.jitsi.videobridge.rest.COLIBRI_WS_*` properties with new `videobridge.websockets.*` keys (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/config/WebsocketServiceConfig.kt:28-130).

## In the system

`ColibriWebSocketService` reads `enabled`, `useTls`, `domains`, `relayDomains`, `serverId` to build URLs and register the servlet (jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketService.kt:37-49, 83-89). `ColibriWebSocketServlet` reads `shouldEnableCompression()` per connection upgrade (jvb/src/main/java/org/jitsi/videobridge/websocket/ColibriWebSocketServlet.java:205). `ColibriWebSocket` reads the keepalive flags and interval for ping scheduling (ColibriWebSocket.java:97-101, 146). `RelayMessageTransport` and `Exporter` read `idleTimeout` for their WebSocket clients (jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayMessageTransport.kt:514; jvb/src/main/kotlin/org/jitsi/videobridge/export/Exporter.kt:479).

## Behavior notes

1. `enabled`: legacy `COLIBRI_WS_DISABLE` inverted, or `videobridge.websockets.enabled` (WebsocketServiceConfig.kt:28-34).
2. `domains`: `videobridge.websockets.domains`, with the legacy single `COLIBRI_WS_DOMAIN`/`videobridge.websockets.domain` prepended if absent; rebuilt on every get so live config changes apply (WebsocketServiceConfig.kt:36-56).
3. `relayDomains` fallback chain: if `videobridge.websockets.relay-domain` is set, prepend it to `relay-domains`; else use `relay-domains` if non-empty; else fall back to the endpoint `domains` list (WebsocketServiceConfig.kt:58-84).
4. `useTls`, `serverId` are guarded by `onlyIf(enabled)`: reading them while websockets are disabled raises `ConfigException.UnableToRetrieve.ConditionNotMet` (WebsocketServiceConfig.kt:89-94, 110-115; asserted in WebsocketServiceConfigTest.kt:30-34).
5. `enableCompression` (`videobridge.websockets.enable-compression`) is also guarded by `onlyIf(enabled)` (WebsocketServiceConfig.kt:98-105). This is the M6 knob of docs/10-performance-playbook.md#4: measure before enabling.
6. Keepalive: `send-keepalive-pings` (boolean), `keepalive-ping-interval`, `idle-timeout` (WebsocketServiceConfig.kt:117-130).

## Rust design

A `WebsocketConfig` struct deserialized once at startup with `serde`, keeping both key families during parity (legacy names normalized the same way: disable inverted to enable, single domain prepended). The `onlyIf(enabled)` guard becomes explicit: disabled config yields no `Option<Tls>` and no server id, and URL building short-circuits — same observable as the exception path in fact 4, without panics. Defaults for keepalive and idle timeout must be captured from the reference `reference.conf` at port time. unverified (defaults live in the upstream config resource, not this file).

## Performance opportunities

None applies. Configuration is read at startup and once per connection upgrade (compression), never per packet or per message (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port `jvb/src/test/kotlin/org/jitsi/videobridge/websocket/config/WebsocketServiceConfigTest.kt`: it covers the legacy/new key merge for `domains`, every branch of the `relayDomains` fallback (fact 3), and the throw-on-disabled guard (fact 4). No wire fixtures needed; risk stays low.

## Open questions

The default values for keepalive ping interval and idle timeout are not in this file. Resolve by reading `videobridge/src/main/resources/reference.conf` upstream before fixing the Rust defaults. Currently unverified.
