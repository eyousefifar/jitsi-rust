---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/RefIq.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/rayo/RefIq.java
lang: java
loc: 124
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: low
requirements: [R-pr-001]
touchpoints: ["ref@urn:xmpp:rayo:1"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["jitsi-xmpp-extensions/src/test/java/org/jitsi/xmpp/extensions/rayo/RefIqProviderTest.java"]
fixtures_needed: ["xmpp/rayo-dial.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/RayoIqProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/DialIq.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/JigasiIqHandler.kt]]"
---
## Purpose

Rayo `ref` IQ: the dial result carrying attribute `uri` (the SIP call reference) (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/RefIq.java:25-33). jigasi answers a dial with this; jicofo forwards it to the client.

## In the system

Parsed by `RayoIqProvider`; `createResult` builds the typed IQ result copying stanza id and swapping from/to (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/RefIq.java:47-55).

## Behavior notes

1. Element `ref`, attribute `uri`, empty-element serialization (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/RefIq.java:25-33, 68-74).
2. `createResult` sets type `result`, keeps the request's stanza id, and mirrors from/to (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/RefIq.java:47-55).

## Rust design

`crates/protocol::rayo::RefIq { uri: String }` plus a helper mirroring fact 2 for the response builder.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: one small IQ per dial. |

## Tests and fixtures

Port `RefIqProviderTest.java`. Shared fixture `xmpp/rayo-dial.xml`.

## Open questions

none.
