---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/condesc/ConferenceDescriptionExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/condesc/ConferenceDescriptionExtension.java
lang: java
loc: 262
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["conference@http://jitsi.org/protocol/condesc"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/condesc/ConferenceDescriptionExtensionProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/condesc/TransportExtension.java]]"
---
## Purpose

XEP-style conference description element `conference` in namespace `http://jitsi.org/protocol/condesc`: attributes `uri`, `auth` (the password), `callid`, `available`, `conference_name`, plus `<transport>` children carrying a transport namespace (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/condesc/ConferenceDescriptionExtension.java:27-35). Legacy Jitsi Desktop conference-discovery feature.

## In the system

Zero consumers in jicofo, jigasi, jibri, jitsi-videobridge, jitsi-meet, lib-jitsi-meet, or prosody plugins (grep 2026-10-22). Dead.

## Behavior notes

1. The password attribute is named `auth`, not `password` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/condesc/ConferenceDescriptionExtension.java:31-32).
2. `available` parses via `Boolean.parseBoolean` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/condesc/ConferenceDescriptionExtension.java:130-133).

## Rust design

Drop. Dead wire surface: no in-scope server component produces or consumes conference descriptions, and stock jitsi-meet never sends them. If multi-protocol conference discovery is ever revived, it is a new design, not this port.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: dead code, no data path. |

## Tests and fixtures

None to port.

## Open questions

none.
