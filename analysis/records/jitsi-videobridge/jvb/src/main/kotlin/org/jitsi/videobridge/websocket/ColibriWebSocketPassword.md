---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketPassword.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketPassword.kt
lang: kt
loc: 32
kind: source
priority: 0
target: bridge
subsystem: control.colibri2
status: done
decision: port
risk: low
requirements: [R-mx-005]
touchpoints: [colibri-ws, colibri-relay-ws]
rust_crates: [rand]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketService.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketPassword.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/websocket/ColibriWebSocketServlet.java]]"
---

## Purpose

Generates the random password that authenticates a colibri WebSocket. The password travels in the advertised URL's `pwd` query parameter, so it uses only URL-safe characters (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketPassword.kt:23-31).

## In the system

`Endpoint` and `Relay` each generate one password at creation and keep it for their lifetime (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:179-183; jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt:205-212). The URL carrying it is built by `ColibriWebSocketService` and advertised in the Colibri2 transport; the peer re-dials that same URL on every reconnect, which is why the value must never rotate (ColibriWebSocketPassword.kt:26-29). `ColibriWebSocketServlet` compares the `pwd` parameter by plain equality against the stored value via `acceptWebSocket` (Endpoint.kt:750-761; Relay.kt:892-902).

## Behavior notes

1. Alphabet is `[a-zA-Z0-9]` (62 characters), chosen with `SecureRandom`; default length 24 (ColibriWebSocketPassword.kt:20-21, 31-32).
2. The password is independent of ICE credentials. Both owners state this explicitly in their field docs (Endpoint.kt:179-180; Relay.kt:205-207).
3. Length 24 and the alphanumeric alphabet give about 143 bits of entropy. No rate limit or lockout exists at this layer; protection is the unguessable value itself plus TLS. unverified (no limit logic in this file or the servlet).

## Rust design

A free function `generate_colibri_websocket_password() -> String` using the `rand` crate with an explicit 62-character alphabet and `OsRng`-backed sampling. Constant-time comparison is unnecessary at this entropy level but cheap: the port compares inside the servlet's auth path (R-mx-005), same as upstream's equality check. No state, no async.

## Performance opportunities

None applies. The function runs once per endpoint or relay creation, never on a data path (docs/10-performance-playbook.md#5 items 1-4: no per-packet or per-message cost).

## Tests and fixtures

No upstream test targets this file (verified by search of `jvb/src/test`). Port coverage comes from the servlet auth tests and the URL fixtures in `fixtures_needed: ["colibri2/"]` of the servlet record. A small Rust unit test asserts alphabet and length.

## Open questions

docs/04-protocol-reference.md:105 says the WebSocket password "equals the ICE pwd". Current source contradicts this: the password is random and ICE-independent (fact 2). The docs/04 sentence describes the legacy v1 flow. Resolve by correcting docs/04 when the colibri-ws row is next edited.
