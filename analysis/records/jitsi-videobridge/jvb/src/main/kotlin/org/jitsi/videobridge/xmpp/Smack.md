---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/Smack.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/Smack.kt
lang: kt
loc: 77
kind: source
priority: 1
target: bridge
subsystem: control.bootstrap
status: done
decision: replace
risk: low
requirements: [R-mx-009]
touchpoints: ["health-check IQ", "conference-modify@jitsi:colibri2", "IceUdpTransport", "dtls fingerprint", "colibri stats IQ"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/XmppConnection.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/config/XmppClientConnectionConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/Smack.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt]]"
---

## Purpose

One-time Smack bootstrap for the bridge process: library init, JID cache sizing, and registration of every XMPP provider the bridge parses (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/Smack.kt:32-76). It is the bridge-side inventory of which XMPP extensions the control plane understands.

## In the system

`Main` calls `Smack.initialize()` before starting the XMPP connection (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt; the call precedes `XmppConnection()` at line 105). Providers come from the `jitsi-xmpp-extensions` repo. The parsed element set maps 1:1 to what `Colibri2ConferenceHandler` and `Endpoint.setTransportInfo` consume.

## Behavior notes

1. Delegates to `org.jitsi.xmpp.Smack.initialize()` first (framework-level setup: SASL, registry defaults) (Smack.kt:33-34).
2. Sets Smack's JID stringprep cache size from `videobridge.apis.xmpp-client.jid-cache-size` (Smack.kt:36; XmppClientConnectionConfig.kt:63-68).
3. Registers IQ providers: force-shutdown, graceful-shutdown, colibri stats (self-registering), health-check, and all colibri2 IQs via `IqProviderUtils.registerProviders()` (Smack.kt:42-75).
4. Registers extension providers by element+namespace: ICE-UDP transport, ICE candidate, rtcp-mux, DTLS fingerprint (Smack.kt:48-71). These four are exactly the transport-description extensions an endpoint sends in `transport-info`.

## Rust design

`decision: replace` — Smack has no Rust counterpart. The port replaces this bootstrap with `crates/xmpp`'s stanza decoder table: a static map from (element, namespace) to a typed parser, covering exactly the element set above (the colibri2 IQ set, the four transport extensions, health-check, version, shutdown IQs, colibri stats). The JID cache becomes unnecessary (Rust stringprep operates without Smack's cache); keep the `jid-cache-size` key accepted-but-ignored so configs port. The record's lasting value is the provider inventory: it lists every XMPP element the bridge must parse, which becomes the decoder coverage checklist for R-mx-009.

## Performance opportunities

none applies. Runs once at startup.

## Tests and fixtures

No upstream test (bootstrap code). Acceptance in the Rust port: a table-driven test asserting every element/namespace pair above decodes, cross-checked against the protocol fixtures of `crates/protocol`.

## Open questions

none.
