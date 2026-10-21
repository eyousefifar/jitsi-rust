---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/UserInfoPacketExt.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/UserInfoPacketExt.java
lang: java
loc: 83
kind: source
priority: 1
target: protocol
subsystem: protocol.presence
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["userinfo@http://jitsi.org/jitmeet/userinfo"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/presence-userinfo.xml"]
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt]]"
---

## Purpose

The `userinfo` presence element with one `robot` boolean attribute. It marks a participant as a robot, such as a SIP gateway or recorder (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/UserInfoPacketExt.java:22-44). Namespace `http://jitsi.org/jitmeet/userinfo`.

## In the system

jicofo registers the provider for parsing (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:112-114). No producer or consumer of the element was found in jicofo, jigasi, jibri, or lib-jitsi-meet in this checkout (grep, 2026-10). It looks like a legacy marker; the port keeps the model because unknown stock components may still send it (unverified which).

## Behavior notes

1. `isRobot` is tri-state: true, false, or null when the attribute is absent or empty (UserInfoPacketExt.java:60-71).
2. `setIsRobot(null)` removes the attribute (UserInfoPacketExt.java:79-82, attribute map semantics in org.jitsi.xmpp.extensions.AbstractPacketExtension.java:314-327).

## Rust design

`struct UserInfo { robot: Option<bool> }` in `crates/protocol`, in the presence-extension bucket. Keep the tri-state exactly (fact 1); do not default to false.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: one attribute on a rare presence element; no hot path. |

## Tests and fixtures

No upstream test exists. `decision: port` reason: the model is ten lines and preserves wire parity for unknown senders; coverage comes from the fixture, not a ported test. Fixture `analysis/fixtures/xmpp/presence-userinfo.xml`: `robot='true'`, `robot='false'`, and attribute absent. Round-trip (R-pr-002).

## Open questions

Which component actually sends `userinfo` today (an older jigasi release?). Resolve by checking jitsi-meet release branches or a deployment capture; if none, downgrade this element to parse-only in `crates/protocol`.
