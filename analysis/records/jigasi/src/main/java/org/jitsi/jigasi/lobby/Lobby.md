---
id: jigasi:src/main/java/org/jitsi/jigasi/lobby/Lobby.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/lobby/Lobby.java
lang: java
loc: 403
kind: source
priority: 1
target: sip
subsystem: sip.lobby
status: done
decision: port
risk: medium
requirements: [R-fc-002, R-fc-006]
touchpoints: ["muc#roominfo_lobbyroom", "muc#roominfo_moderator_identity", "conference@http://jitsi.org/protocol/jitsi-meet"]
rust_crates: [tokio, tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: ["muc-presence/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/CallContext.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/sounds/SoundNotificationManager.java]]"
  - "[[lib-jitsi-meet:modules/xmpp/Lobby.js]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorsManager.kt]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_lobby_rooms.lua]]"
---
## Purpose

`Lobby` parks a SIP caller in the conference's lobby room when the main room requires lobby approval. It joins the lobby under the call's resource, plays waiting sounds, and reacts to MUC invitation, kick, leave-with-alternate, and room-destroyed events to either grant access into the main room or reject the caller (Lobby.java:35-45, 128-135, 198-231).

## In the system

`JvbConference` constructs it when a `REGISTRATION_REQUIRED` MUC join failure carries the lobby room JID, and parks there instead of the main room (JvbConference.java:1170-1243, per the `JvbConference` record fact 7). It holds the `SipGatewaySession` for sounds and SIP INFO notifications (93-95, 238-242) and calls back into `JvbConference.joinConferenceRoom` and `setLobbyEnabled(false)` (218, 351-355). The client-side counterpart is `lib-jitsi-meet:modules/xmpp/Lobby.js`; the focus side that approves or denies is the visitors/lobby flow around `jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorsManager.kt` and the lobby reviewer in jicofo.

## Behavior notes

1. Data-form field names: `muc#roominfo_lobbyroom` (the lobby room advertised by the main room) and `muc#roominfo_moderator_identity` (single-moderator mode); both are constants here, parsed upstream in `JvbConference` (Lobby.java:55-60; JvbConference.java:2248-2360).
2. `join()` finds the lobby room, decorates it with the session's MUC display name as a `Nick` presence extension, joins with the lobby JID's resource part, then fires `notifyOnLobbyWaitReview` (128-160, 387-402). Missing display name logs an error and joins bare (397-400).
3. Access granted arrives as a MUC invitation to the main room: the invitation's optional password goes into the `CallContext` (208-212), the SIP side gets the allowed-join and lobby-left notifications plus a sound (236-243), then `jvbConference.joinConferenceRoom()` runs and the lobby is left (216-225).
4. Rejection arrives as `LOCAL_USER_KICKED`: denied sound, `notifyLobbyRejectedJoin` SIP INFO, leave (267-277).
5. `LOCAL_USER_LEFT` and `LOCAL_USER_ROOM_DESTROYED` with an `alternateAddress` mean the lobby was disabled or the caller was moved: verify the alternate JID matches the main room JID (warn only on mismatch), leave, notify access granted, `setLobbyEnabled(false)`, and rejoin (278-311, 326-360).
6. Destroyed with no alternate address plays the room-destroyed sound and stays out (297-304).
7. Both event callbacks hop into `jvbConference.xmppInvokeQueue` before touching state (201, 255); leave() removes the listeners first so a destroy+leave pair does not double-deliver (336-346, 177-179).
8. Listener registration is on the MUC op-set, not the room; `leaveRoom` nulls `mucRoom` and later events fall through the `evt.getChatRoom().equals(this.mucRoom)` guard (149-151, 181-189, 262).

## Rust design

Lobby state folds into the session's `JvbConference` actor as `ConferenceState::Lobby { lobby_jid }`, not a separate object: the actor already serializes MUC events (the `xmppInvokeQueue` hop in fact 7 disappears). Events map to the XMPP client's MUC event enum: `Invited { password }`, `Kicked`, `Left { alternate }`, `Destroyed { alternate }`. Grant (fact 3) and move (fact 5) both run the same `access_granted` path: store password, notify SIP side, rejoin main room, clear lobby state. The double-delivery guard (facts 7-8) becomes state-machine totality: after leaving, events for the old room are dropped by comparing room JIDs.

The `Nick` presence decoration (fact 2) and the two data-form fields (fact 1) stay wire-identical; the prosody plugin owns the server side. `crates/xmpp` serves the lobby room, so this record constrains its approval and destroy-with-alternate semantics.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Event-driven control flow with a handful of events per lobby wait; checklist items 1-5 do not apply |

## Tests and fixtures

No upstream test drives `Lobby` directly; `JvbConference` lobby entry is sketched in the `JvbConference` record open question 3. Port-level tests: invitation grants with password capture (fact 3), kick rejects with SIP INFO (fact 4), destroy-with-alternate rejoins and warns on JID mismatch (fact 5), double-event guard after leave (facts 7-8). Fixture: `muc-presence/` lobby join/leave presence, an invitation stanza with a room password, and a destroy presence carrying an alternate address.

## Open questions

1. The exact prosody lobby plugin wire behavior (invitation content, destroy `alternateAddress` format) lives in jitsi-meet's prosody plugins, outside `reference/jigasi`; `unverified`. Capture a lobby session trace before writing the `muc-presence/` lobby fixtures and before finalizing `crates/xmpp` lobby support. blocked: needs live capture or deployment survey — not statically answerable
2. Whether the single-moderator field (fact 1) changes jigasi behavior at all; it is only declared here. Confirm in the `JvbConference` record's room-metadata handling. blocked: not answerable from the corpus; needs port-time verification

## 