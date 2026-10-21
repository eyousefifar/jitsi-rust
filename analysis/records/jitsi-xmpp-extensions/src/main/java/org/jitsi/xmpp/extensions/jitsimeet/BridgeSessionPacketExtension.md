---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/BridgeSessionPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/BridgeSessionPacketExtension.java
lang: java
loc: 148
kind: source
priority: 1
target: protocol
subsystem: protocol.focus
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002, R-pr-003, R-fc-004]
touchpoints: ["bridge-session@http://jitsi.org/protocol/focus", "jingle@urn:xmpp:jingle:1"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["jicofo/src/test/kotlin/org/jitsi/jicofo/conference/IceRestartTest.kt"]
fixtures_needed: ["jingle/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/IceStatePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQ.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.jingle.js]]"
---

## Purpose

The `bridge-session` extension inside Jingle session-initiate, session-terminate, and session-info IQs. It names the client's media session on the bridge (`id`), its region (`region`), and carries two request flags: `restart` (re-create the whole session) and `ice-restart` (rotate ICE in place) (jitsi-xmpp-extensions:.../BridgeSessionPacketExtension.java:21-63).

## In the system

jicofo sends it in session-initiate with id and region (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java:385) and parses it in `Participant.onSessionInfo` and `onSessionTerminate` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt:470-478, 527-540). Registration is a generic extension provider in jicofo's Smack bootstrap (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:99-103). The client reads the id from session-accept/offer (lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts:1732-1737, strophe.jingle.js:228) and sends `ice-restart` in session-info (JingleSessionPC.ts:1770-1802).

## Behavior notes

1. Element `bridge-session`, namespace `http://jitsi.org/protocol/focus`, attributes `id`, `region`, `restart`, `ice-restart` (jitsi-xmpp-extensions:.../BridgeSessionPacketExtension.java:33-63).
2. `isRestart()` and `isIceRestart()` use `Boolean.parseBoolean` on the attribute string; a missing attribute yields false (`parseBoolean(null)` is false) (jitsi-xmpp-extensions:.../BridgeSessionPacketExtension.java:100-120).
3. Setters take nullable `Boolean`; null removes the attribute (jitsi-xmpp-extensions:.../BridgeSessionPacketExtension.java:109-111, 126-128).
4. `id` and `region` are plain strings (jitsi-xmpp-extensions:.../BridgeSessionPacketExtension.java:83-95, 135-147).
5. jicofo's ICE-restart path requires `ice-restart=true` in session-info, maps rejection to `feature_not_implemented` (disabled), `resource_constraint` (rate limit), or `item_not_found` (unknown id) (jicofo:.../Participant.kt:483-519).
6. On session-terminate, `restart=true` asks jicofo for a full re-invite; jicofo counts and rate-limits it (jicofo:.../Participant.kt:527-540).
7. The client refuses an in-place restart without a known bridge session id and sends `<bridge-session ice-restart='true' id='...'/>` (lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts:1786-1802).

## Rust design

A `BridgeSession { id: Option<String>, region: Option<String>, restart: Option<bool>, ice_restart: Option<bool> }` in `crates/protocol`, attached to the Jingle session-info/terminate model as an extension slot. Keep tri-state booleans (absent vs true vs false) to match fact 2's wire reading. The focus-side error taxonomy of fact 5 lives in `crates/focus`, not here.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: per-session control element, sent on connect/terminate/restart, not per packet or per message burst. |

## Tests and fixtures

Port `IceRestartTest.kt` (jicofo) — it exercises bridge-session id round trip and the restart request flow. Fixture (`jingle/`): session-initiate with `bridge-session id region`, session-info with `ice-restart='true'`, session-terminate with `restart='true'`.

## Open questions

1. Whether `region` is still populated by all deployments (relay cascades use it); confirm when porting bridge selection ([jicofo:jicofo-selector/.../Bridge.kt] record).
