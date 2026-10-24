---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/IceStatePacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/IceStatePacketExtension.java
lang: java
loc: 46
kind: source
priority: 1
target: protocol
subsystem: protocol.focus
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["ice-state@http://jitsi.org/protocol/focus", "jingle@urn:xmpp:jingle:1"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/BridgeSessionPacketExtension.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt]]"
---
## Purpose

The `ice-state` extension inside a Jingle `session-info` IQ: the client's ICE connection state for its bridge session (jitsi-xmpp-extensions:.../IceStatePacketExtension.java:21-37). Element `ice-state`, namespace `http://jitsi.org/protocol/focus`, state string in the element text.

## In the system

jicofo registers a generic parse provider (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:93-97) and reads it in `Participant.onSessionInfo` next to `bridge-session` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt:475-481): only the value `failed` (case-insensitive) matters; it counts a metric and calls `conference.iceFailed`. No sender of `ice-state` exists in the current lib-jitsi-meet or jitsi-meet trees (grep, unverified beyond that grep) — treat as a legacy-client signal the focus must still accept.

## Behavior notes

1. Element `ice-state`, namespace reused from `ConferenceIq.NAMESPACE` (jitsi-xmpp-extensions:.../IceStatePacketExtension.java:32-37).
2. The state is raw text (`getText()`); no enum or validation in the class (jitsi-xmpp-extensions:.../IceStatePacketExtension.java:26-46).
3. jicofo ignores every value except `failed`; unknown values log info and return no error (jicofo:.../Participant.kt:475-481).
4. A `failed` state increments `participants_ice_failed` and triggers conference-level ICE-failure handling (jicofo:.../Participant.kt:480-483).

## Rust design

`struct IceState { state: String }` in `crates/protocol`, text-body child of the session-info model alongside [BridgeSessionPacketExtension.md](BridgeSessionPacketExtension.md). Keep it a plain string; the `failed` comparison (case-insensitive, fact 3) is a focus-side constant. Unknown values must parse and be ignored silently (R-pr-003).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: one text element per ICE state change per session; rare and tiny. |

## Tests and fixtures

No upstream test. Fixture (`jingle/`): session-info carrying `<ice-state>failed</ice-state>` and one carrying an unknown value, pinning facts 2-3 against jicofo's handler.

## Open questions

1. Which client versions send `ice-state`, and with which value set (ICE states from old lib-jitsi-meet: `checking|connected|completed|failed|disconnected`?). Resolve from the lib-jitsi-meet git history or a stock-client capture before pinning an enum in Rust. resolved: no ice-state sender exists in the current lib-jitsi-meet tree (grep = 0 hits); JitsiConference.ts:2018-2021 reads the ICE state internally for restart fallback only. The value set of older clients stays a git-history/capture question (blocker named)
