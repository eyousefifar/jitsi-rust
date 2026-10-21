---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/StartMutedPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/StartMutedPacketExtension.java
lang: java
loc: 91
kind: source
priority: 1
target: protocol
subsystem: protocol.presence
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["startmuted@http://jitsi.org/jitmeet/start-muted"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["jitsi-xmpp-extensions/src/test/java/org/jitsi/xmpp/extensions/jitsimeet/StartMutedProviderTest.java"]
fixtures_needed: ["xmpp/startmuted.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/StartMutedProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQ.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/JsonMessageExtension.java]]"
---

## Purpose

The `startmuted` element: the audio and video muted state a participant should start with. Two boolean attributes `audio` and `video`, namespace `http://jitsi.org/jitmeet/start-muted` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/StartMutedPacketExtension.java:31-46).

## In the system

Two wire uses. The focus attaches it to the Jingle invite when the room policy starts participants muted (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java:376-382, inside the [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQ.java]] session-initiate). Clients also broadcast it in MUC presence as the sender's own policy (lib-jitsi-meet:JitsiConference.ts:4582-4584, marked legacy in favor of room metadata). Room metadata carries the modern `startMuted` JSON form ([[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/JsonMessageExtension.java]] payload, jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/JsonMessage.kt:112-114). jigasi reacts to it in `onSessionStartMuted` (jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java:1673).

## Behavior notes

1. Getters use `Boolean.parseBoolean` on the attribute string; a missing attribute parses null to false (StartMutedPacketExtension.java:78-90).
2. Setters always write both attributes when set; the element has no text or children (:60-72).
3. Both attributes are independent; the focus sets only the ones the policy demands (ParticipantInviteRunnable.java:378-381 sets both from separate flags).

## Rust design

`struct StartMuted { audio: Option<bool>, video: Option<bool> }` in `crates/protocol`. Keep `Option`, not `bool`, so an omitted attribute round-trips (fact 1's parse collapses to false, but stock senders may omit; R-pr-003). The focus port writes it into session-initiate exactly when the per-room start-muted policy is active (ParticipantInviteRunnable.java:376-382).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: two attributes on one invite or one presence; nothing recurring per packet. |

## Tests and fixtures

Port StartMutedProviderTest.java (covers parse). Fixture `analysis/fixtures/xmpp/startmuted.xml`: a session-initiate carrying the element, a presence carrying it, and one with attributes omitted. Round-trip (R-pr-002).

## Open questions

none.
