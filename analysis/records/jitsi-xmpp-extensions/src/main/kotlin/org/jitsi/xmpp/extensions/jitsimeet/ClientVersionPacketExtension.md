---
id: jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/jitsimeet/ClientVersionPacketExtension.kt
repo: jitsi-xmpp-extensions
path: src/main/kotlin/org/jitsi/xmpp/extensions/jitsimeet/ClientVersionPacketExtension.kt
lang: kt
loc: 50
kind: source
priority: 1
target: protocol
subsystem: protocol.focus
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["client-version@http://jitsi.org/protocol/focus"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["jitsi-xmpp-extensions/src/test/kotlin/org/jitsi/xmpp/extensions/jitsimeet/ClientVersionPacketExtensionTest.kt"]
fixtures_needed: ["jingle/session-accept.xml"]
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIq.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java]]"
---

## Purpose

The `client-version` extension a stock client includes in the Jingle `session-accept` it sends to the focus. One optional attribute `version` (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/jitsimeet/ClientVersionPacketExtension.kt:26-32). The focus uses it for logging, mostly when a client misses a required capability (jitsi-xmpp-extensions:.../ClientVersionPacketExtension.kt:22-25).

## In the system

Namespace reuses `ConferenceIq.NAMESPACE` = `http://jitsi.org/protocol/focus` (jitsi-xmpp-extensions:.../ClientVersionPacketExtension.kt:38; ConferenceIq.java:39). The extension self-registers its provider (lines 42-48); jicofo calls that registration in its Smack bootstrap (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:154). `JingleSession.doProcessIq` extracts it from `session-accept`, stores it as `clientVersion`, logs it, and exports it in Jicofo stats as `client_version` (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt:164-176, 400).

## Behavior notes

1. Element `client-version`, single attribute `version`, optional and nullable on read (jitsi-xmpp-extensions:.../ClientVersionPacketExtension.kt:31-40).
2. No text body and no children; the generic provider ignores anything extra (lines 42-48; R-pr-003).
3. Placement is inside a Jingle IQ (session-accept), not presence; the focus never sends it (jicofo:.../JingleSession.kt:171-175).
4. The value is opaque: no format validation anywhere in the parse path (lines 27-32).

## Rust design

`ClientVersion { version: Option<String> }` in `crates/protocol`, one attribute round-trip. Wire-compatible by construction. The focus crate stores it on the Jingle session for logs and stats, mirroring JingleSession.kt:164-176.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: one attribute parsed once per session-accept. Nothing on a data path. |

## Tests and fixtures

Port `ClientVersionPacketExtensionTest.kt` (round-trip). Fixture (`jingle/session-accept.xml`): a session-accept IQ carrying `client-version` next to the jingle content — needed anyway by the JingleSession record.

## Open questions

1. Older clients may send the extension without the `version` attribute or not at all; both must stay non-errors (unverified against real captures — confirm with a client session-accept fixture).
