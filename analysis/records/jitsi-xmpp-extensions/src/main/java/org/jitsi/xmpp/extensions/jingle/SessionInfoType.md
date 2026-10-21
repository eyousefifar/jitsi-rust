---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SessionInfoType.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/SessionInfoType.java
lang: java
loc: 63
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002]
touchpoints: ["session-info@urn:xmpp:jingle:apps:rtp:info:1"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/session-info.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SessionInfoPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/MuteSessionInfoPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JinglePacketFactory.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
---

## Purpose

The closed vocabulary of `session-info` element names (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SessionInfoType.java:19-23). One enum value per wire element.

## In the system

Consumed by `SessionInfoPacketExtension` (element name = `toString()`), `MuteSessionInfoPacketExtension` (mute/unmute selection), and `JinglePacketFactory` (ringing). The IQ parser resolves element names back to enum values with `SessionInfoType.valueOf` (JingleIQProvider.java:351-370).

## Behavior notes

1. Six values: `active`, `hold`, `mute`, `ringing`, `unhold`, `unmute`; the javadoc gives each one's XEP meaning, including `active` applying to the whole session with no `name` attribute (SessionInfoType.java:32-62).
2. The enum name is the wire element name verbatim; `toString()` is the default `Enum.toString` (SessionInfoType.java:32-62).
3. Parse path: `SessionInfoType.valueOf(elementName)` throws `IllegalArgumentException` on an unknown name, so an unknown session-info element aborts that child parse (JingleIQProvider.java:353). The Rust port should instead skip the unknown element (R-pr-003); this is a deliberate deviation to keep forward compatibility.
4. mute/unmute carry the `name` attribute through the subclass; the enum itself holds no state (JingleIQProvider.java:356-364).

## Rust design

`enum SessionInfoType { Active, Hold, Mute, Ringing, Unhold, Unmute }` with `as_str()` and `from_str() -> Option<Self>`; `from_str` returns `None` for unknown names so the parser can skip (fact 3 deviation). Lives next to the SessionInfo payload type in `crates/protocol`.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Pure enum; no allocation, no I/O. |

## Tests and fixtures

No upstream test for the enum itself. The `jingle/session-info.xml` fixture in the SessionInfoPacketExtension record covers the name mapping both directions.

## Open questions

- none.
