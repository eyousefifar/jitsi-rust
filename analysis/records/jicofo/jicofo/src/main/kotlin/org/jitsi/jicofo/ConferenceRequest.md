---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceRequest.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceRequest.kt
lang: kt
loc: 94
kind: source
priority: 2
target: focus
subsystem: control.client-protocol
status: done
decision: port
risk: low
requirements: [R-fc-003, R-fc-010]
touchpoints: ["<conference> (http://jitsi.org/protocol/focus)"]
rust_crates: [serde, serde_json]
perf_items: 0
tests_to_port: ["jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceRequestTest.kt"]
fixtures_needed: ["focus-iq/"]
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIqProvider.java]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceRequestTest.kt]]"
---
## Purpose

A generic JSON DTO of the `conference` IQ — the request to create or join a conference — used by the REST mirror and convertible in both directions with `ConferenceIq` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceRequest.kt:30-44).

## In the system

The ktor REST endpoint receives a `ConferenceRequest` body and answers with `ConferenceRequest.fromConferenceIq(response)` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ktor/Application.kt:159, 185). `ConferenceIqHandler` handles the XMPP form of the same fields (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt:171).

## Behavior notes

1. Fields: room, ready, focusJid, sessionId, machineUid, identity, vnode, and a properties map; Jackson serializes with `NON_EMPTY` inclusion and ignores unknown fields (ConferenceRequest.kt:33-44).
2. `toConferenceIq` copies every present field onto a `ConferenceIq`, parses the room string into a JID, and attaches an optional token plus the properties map (ConferenceRequest.kt:45-72).
3. `fromConferenceIq` reads the same fields back out of a `ConferenceIq`, including `propertiesMap` (ConferenceRequest.kt:77-86).
4. `toJson`/`parseJson` share one static `ObjectMapper` (ConferenceRequest.kt:74, 88-92).
5. The JSON field names are the REST wire contract; stock REST callers depend on them (R-fc-010).

## Rust design

One serde `ConferenceRequest` struct: `Option<String>` fields, `skip_serializing_if = "Option::is_none"`, unknown fields ignored via `#[serde(default)]` on the struct (serde ignores unknown by default). Conversion functions to/from the protocol crate's `ConferenceIq` model. Room parsing reuses the JID parser and propagates the XmppStringprepException as an error. Property handling must keep the `<property name=... value=...>` mapping.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | One small JSON parse per conference request; the REST mirror is opt-in and low rate (docs/10-performance-playbook.md#5 item 1). |

## Tests and fixtures

Port `jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceRequestTest.kt`: JSON round-trip, unknown-field tolerance, IQ conversion with properties. Add a fixture capturing a real REST request/response pair under `fixtures/focus-iq/` so the JSON shape stays byte-comparable.

## Open questions

1. Does the REST mirror accept the same field set as the IQ (e.g. token handling differs — token is a toConferenceIq parameter only)? Resolve against `Application.kt` when its record is written. resolved: see analysis/records/jicofo/jicofo/src/main/java/org/jitsi/jicofo/auth/ExternalJWTAuthority.md (corpus complete)
