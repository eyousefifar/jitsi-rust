---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Sctp.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri2/Sctp.java
lang: java
loc: 167
kind: source
priority: 0
target: protocol
subsystem: protocol.colibri2
status: done
decision: replace
risk: medium
requirements: [R-pr-001]
touchpoints: ["sctp@jitsi:colibri2"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["src/test/java/org/jitsi/xmpp/extensions/colibri2/SctpTest.java"]
fixtures_needed: ["colibri2/sctp-endpoint", "colibri2/sctp-relay-role-mirror"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/IqProviderUtils.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Transport.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializer.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONDeserializer.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SctpMapExtension.java]]"
---

## Purpose

The `<sctp>` element (namespace `jitsi:colibri2`): signals one SCTP data-channel connection for an endpoint or relay, with a `role` attribute (`client`/`server`) and an optional `port` (jitsi-xmpp-extensions:.../Sctp.java:33-53).

## In the system

A child of `<transport>` ([[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Transport.java]]:109-112, 163-167). The focus sets it on relay create when the SCTP bridge channel is configured, choosing `CLIENT` when the local bridge is active and `SERVER` otherwise (jicofo:.../Colibri2Session.kt:694-700). The bridge validates it on endpoint create: SCTP disabled means `feature_not_implemented`, role must be `SERVER` or absent, and port must be absent or 5000; then it creates the SCTP connection (Colibri2ConferenceHandler.kt:214-235). Responses carry port 5000 with role `SERVER` for endpoints and the mirrored role for relays (handler facts 15, 18). Provider registered at IqProviderUtils.java:182.

## Behavior notes

1. Element `sctp`, namespace `jitsi:colibri2` (jitsi-xmpp-extensions:.../Sctp.java:33-43).
2. `Role` is the enum `CLIENT`/`SERVER`. The builder serializes lowercase (`toString().toLowerCase`); the parser is case-insensitive (`valueOf(role.toUpperCase())`) (Sctp.java:59-62, 74-80, 157-165).
3. `port` is optional. The provider rejects non-numeric values with `SmackParsingException`; the builder does no validation of its own (Sctp.java:117-128, 134-155).
4. The provider also rejects unknown role values (Sctp.java:104-115). An invalid `sctp` element aborts the whole IQ parse.
5. Wire-visible rules enforced by the bridge, not this class: role must be `SERVER` or absent on endpoint create (anything else, including `CLIENT`, is `feature_not_implemented`), and port must be 5000 or absent (`DcSctpTransport.DEFAULT_SCTP_PORT`; a different port is `bad_request`) (Colibri2ConferenceHandler.kt:214-235).

## Rust design

`decision: replace`. In `crates/protocol`: `struct Sctp { role: Option<Role>, port: Option<u16> }` with `enum Role { Client, Server }`. Serialize role lowercase (fact 2); omit unset fields. Parse role case-insensitively and port as an integer; unknown role or non-numeric port fail the parse (facts 3-4). The bridge-side role/port policy of fact 5 lives in the handler port ([[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]] fact 8); the constant 5000 should be one shared `DEFAULT_SCTP_PORT` in `crates/bridge`, referenced by the protocol crate's tests only.

## Performance opportunities

None applies. Two optional attributes per transport element, present on at most one transport per endpoint (docs/10-performance-playbook.md#5 items 1-5 all trivially bounded; not a per-packet path).

## Tests and fixtures

Port `src/test/java/org/jitsi/xmpp/extensions/colibri2/SctpTest.java` (worklist item) for round-trip and error values. Fixtures: `colibri2/sctp-endpoint` — endpoint create transport with `<sctp role='server'/>` and the response carrying `<sctp role='server' port='5000'/>`; `colibri2/sctp-relay-role-mirror` — relay request role `client` answered with role `server` (handler fact 18). Add one invalid-role and one non-numeric-port error fixture from facts 3-4.

## Open questions

none
