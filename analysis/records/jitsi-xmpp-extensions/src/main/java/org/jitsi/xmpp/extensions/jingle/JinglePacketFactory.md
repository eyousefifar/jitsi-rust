---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JinglePacketFactory.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/JinglePacketFactory.java
lang: java
loc: 488
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002]
touchpoints: ["jingle@urn:xmpp:jingle:1"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/session-terminate.xml", "jingle/transport-info.xml", "jingle/session-info-ringing.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleAction.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/Reason.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ReasonPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SessionInfoPacketExtension.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt]]"
---

## Purpose

Static builders for outgoing `JingleIQ`s: session-initiate, session-accept, description-info, transport-info, content-add/accept/reject/modify/remove, session-terminate (busy/bye/cancel), and session-info (ringing and friends). One place that fixes which attribute each action carries.

## In the system

The only main-tree caller is jicofo's `JingleSession.terminate`, which sends `createSessionTerminate` output (jicofo:.../JingleSession.kt:222-245). The other builders are legacy telephony surface kept for parity; jicofo builds `session-initiate`, `transport-info`, and source IQs inline instead (jicofo:.../JingleSession.kt:289, 315, 385; jicofo-common/.../JingleUtils.kt:28-47). A commented-out jitsi-hammer use exists (jitsi-hammer:src/main/java/org/jitsi/hammer/Hammer.java:301).

## Behavior notes

1. Every builder sets `type = set` and from/to. `session-initiate` and `transport-info` set `initiator = from`; `session-accept` and `description-info` set `responder = from`; terminate and the content family set neither (JinglePacketFactory.java:208-225, 243-260, 279-296, 311-330, 172-190).
2. `createSessionTerminate(from, to, sid, reason, reasonText)` wraps one `ReasonPacketExtension`; `createBusy`/`createBye`/`createCancel` are fixed-reason wrappers (busy, success with "Nice talking to you!", cancel with "Oops!") (JinglePacketFactory.java:104-190).
3. `createRinging` derives from/to/sid from the received session-initiate and sends `session-info` with a `ringing` payload (JinglePacketFactory.java:45-51).
4. `createContentReject` is the only builder that tolerates a null content list (JinglePacketFactory.java:419-423).
5. The class has an upstream TODO to deduplicate the near-identical bodies (JinglePacketFactory.java:28-30). The port takes that dedup as a builder function, not as new wire behavior.

## Rust design

One `fn build_jingle(action, sid, from, to, initiator: Option<Jid>, responder: Option<Jid>, contents, reason) -> JingleIq` in `crates/protocol`, plus thin named wrappers for the seven semantic builders. The wrappers encode fact 1 exactly; keep them so reimplementation agents get the wire shape without re-reading upstream. No I/O, no async.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Pure constructors; one allocation per message is inherent. |

## Tests and fixtures

No upstream test. Port as builder unit tests asserting the attribute sets of fact 1 for each builder, plus fixtures `jingle/session-terminate.xml` (reason + text), `jingle/transport-info.xml` (initiator attribute present), and `jingle/session-info-ringing.xml` (empty `jingle` element with a session-info child). Round-trip each (R-pr-002).

## Open questions

- none.
