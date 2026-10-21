---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/MuteSessionInfoPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/MuteSessionInfoPacketExtension.java
lang: java
loc: 70
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["mute@urn:xmpp:jingle:apps:rtp:info:1", "unmute@urn:xmpp:jingle:apps:rtp:info:1"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/session-info-mute.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SessionInfoPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SessionInfoType.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQ.java]]"
---

## Purpose

The `mute`/`unmute` session-info element (XEP-0167 info namespace `urn:xmpp:jingle:apps:rtp:info:1`). It is a `SessionInfoPacketExtension` plus one optional `name` attribute naming the muted media session.

## In the system

Created only by the parser: `JingleIQProvider` builds it when a session-info element named `mute`/`unmute` arrives, passing the `name` attribute (JingleIQProvider.java:355-365). The built value lands in `JingleIQ.sessionInfo` (JingleIQ.java:389-404). No jicofo or bridge main-tree code constructs it; the client-focus mute control users see (`http://jitsi.org/jitmeet/audio`, docs/04 section 3) is a different element. This one is the legacy jingle-level mute signal, still parsed for compatibility.

## Behavior notes

1. Element name is the session-info type string: `mute` or `unmute`, decided by the constructor's boolean (MuteSessionInfoPacketExtension.java:41-46).
2. The constructor passes null to `setAttribute`, which *removes* the attribute from the map (AbstractPacketExtension.java:318-331: null → `attributes.remove`; MuteSessionInfoPacketExtension.java:44), so a null name serializes as absent.
3. `isMute` compares the type slot; `getName` returns the attribute or null for "all active sessions" (MuteSessionInfoPacketExtension.java:54-69).
4. Session-info elements live in namespace `urn:xmpp:jingle:apps:rtp:info:1` (SessionInfoPacketExtension.java:31); the full type set is active, hold, mute, ringing, unhold, unmute (SessionInfoType.java:27-71).

## Rust design

Model as one `SessionInfo` enum in `crates/protocol`: `Active | Hold | Unhold | Ringing | Mute { name: Option<String> } | Unmute { name: Option<String> }`. The dedicated Java class collapses into the two payload-bearing variants; the serializer writes the element name from the variant. Parsing follows the JingleIQProvider namespace-first rule.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | One small element per control message; no allocation, locks, or syscalls worth removing. |

## Tests and fixtures

No upstream test. Fixture `jingle/session-info-mute.xml` covers four cases: mute with name, mute without name, unmute with name, and a non-mute session-info (`active`) to pin the dispatch split (JingleIQProvider.java:355-372). Round-trip all (R-pr-002).

## Open questions

- Who, if anyone, still sends jingle-level mute on the wire today. Resolve by capturing a live session; if absent, keep parse-only tolerance and mark construction support as parity-only.
