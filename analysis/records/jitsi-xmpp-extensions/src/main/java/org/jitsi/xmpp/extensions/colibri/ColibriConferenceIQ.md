---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriConferenceIQ.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriConferenceIQ.java
lang: java
loc: 39
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: low
requirements: [R-pr-001]
touchpoints: ["conference@http://jitsi.org/protocol/colibri"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/WebSocketPacketExtension.java]]"
---
## Purpose

Two string constants only: element `conference`, namespace `http://jitsi.org/protocol/colibri` — the colibri v1 namespace holder (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriConferenceIQ.java:26-39).

## In the system

Other colibri v1 classes (`ColibriStatsExtension`, shutdown IQs, `WebSocketPacketExtension`) copy `NAMESPACE` from here. The actual v1 `conference` IQ class lives in jitsi-videobridge, not here.

## Behavior notes

1. `ELEMENT = "conference"`, `NAMESPACE = "http://jitsi.org/protocol/colibri"` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriConferenceIQ.java:31-37).

## Rust design

A `pub const COLIBRI_V1_NAMESPACE: &str` in `crates/protocol`. The v1 conference IQ itself is ported with the bridge crate (docs/04 keeps colibri v1 as "bridge channel support" namespace), not as a protocol struct here.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: constants only. |

## Tests and fixtures

No dedicated upstream test exists; that is the written reason for empty `tests_to_port` per docs/11 rule 3.1.2.

## Open questions

none.
