---
id: lib-jitsi-meet:modules/xmpp/Lobby.js
repo: lib-jitsi-meet
path: modules/xmpp/Lobby.js
lang: js
loc: 521
kind: source
priority: 0
target: client
subsystem: client.muc
status: done
decision: adapt
risk: medium
requirements: [R-cl-003]
touchpoints: ["MUC presence", "MUC#user invite", "json-message", "muc#roomconfig members_only", "jabber.org/protocol/nick"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["muc/"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/StropheErrorHandler.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:JitsiConferenceErrors.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/moderator.js]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/lobby/Lobby.java]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_lobby_rooms.lua]]"
---

## Purpose

`Lobby` is the client side of the members-only waiting room. It enables or disables members-only mode on the main room, joins the separate lobby MUC, and relays lobby membership events (join, leave, approve, deny, email update) onto the main room's event emitter (lib-jitsi-meet:modules/xmpp/Lobby.js:18-21).

## In the system

`ChatRoom` constructs it once at room creation unless `enableLobby: false` (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:394-396), and reads the lobby room jid from the main room's disco info `muc#roominfo_lobbyroom` field (ChatRoom.ts:693; the presence-error path is ChatRoom.ts:1968). `JitsiConference` exposes it as the public lobby API: `getLobby().enable/disable/join/sendMessage/denyAccess/approveAccess` and friends (lib-jitsi-meet:JitsiConference.ts:5100-5234). The Prosody plugin `mod_muc_lobby` is the server counterpart; the approval path is a standard MUC `invite` (Lobby.js:500-519).

## Behavior notes

1. Support is a disco-derived flag on the XMPP connection (`xmpp.lobbySupported`), not a room property (Lobby.js:55-57; lib-jitsi-meet:modules/xmpp/xmpp.ts:663).
2. `enable()` waits for the room disco info if it has not arrived, then either no-ops when `membersOnlyEnabled` is already true or calls `room.setMembersOnly(true)` (Lobby.js:64-106). `disable()` requires moderator, an existing lobby room, and members-only currently on; it only flips the flag off, leaving the lobby room (Lobby.js:113-120).
3. Moderators auto-join the lobby room when role changes or members-only flips, via `_maybeJoinLobbyRoom` on `LOCAL_ROLE_CHANGED` and `MUC_MEMBERS_ONLY_CHANGED` (Lobby.js:35-41, 262-275).
4. The lobby room is a real MUC join with disco info, focus, and room-creation retry disabled; the domain is taken from the lobby room jid, which the server may place on a custom domain (Lobby.js:287-302).
5. Moderator path (Lobby.js:312-362): presence `email` children become `MUC_LOBBY_MEMBER_UPDATED`; lobby joins are dropped when the participant is already in the main room or any breakout room, else emitted as `MUC_LOBBY_MEMBER_JOINED` with nickname and avatar; lobby leaves become `MUC_LOBBY_MEMBER_LEFT`; lobby destruction emits a left event per remaining member.
6. Waiting-participant path (Lobby.js:363-415): a self-kick becomes `MUC_DENIED_ACCESS`; a muc#user invite on the main room triggers `mainRoom.join(password)`; lobby destruction with a main-room jid means lobby was disabled and the client re-joins the main room, while destruction without one re-emits `MUC_DESTROYED`; a successful main-room join while waiting makes the client leave the lobby.
7. Non-moderators send their display name as a `nick` presence child and, after join, a second presence carrying `email` (Lobby.js:304-310, 417-426). The email value is read back by moderators at fact 5.
8. `denyAccess` resolves the lobby member by resource and kicks it (Lobby.js:450-463). `approveAccess` collects full jids for the requested ids and sends ONE message to the main room jid with a `muc#user` x element holding one `invite` child per participant; for breakout rooms the invite goes to the main room's jid (Lobby.js:469-519).
9. Message helpers (`sendMessage`, `sendPrivateMessage`, retraction add/remove, `getLocalId`) are thin wrappers over the lobby room, with resource extraction for stable lobby-local ids (Lobby.js:128-228). `getLocalId` is the lobby MUC resource, distinct from the main room endpoint id (Lobby.js:193-197).
10. `leave()` leaves the lobby room and swallows errors, then clears `lobbyRoom`; leaving twice rejects (Lobby.js:235-247).

## Rust design

No port. Server conformance is the deliverable: our Prosody plugin port (`crates/xmpp`) must produce the shapes this file consumes. The MUC invite of fact 8 is the promotion mechanism, so `mod_muc_lobby` behavior (deny = kick with `MUC_DENIED_ACCESS` shape, destroy-with-jid on lobby disable) is a test-oracle requirement, not client work (docs/06-topology.md). For a Rust headless test client: `Lobby { lobby_room_jid: Option<Jid>, room: RoomHandle }` with the fact 6 state machine as an enum `Waiting | Moderating | Left`.

## Performance opportunities

None applies. Lobby traffic is a handful of presences and one invite message per promotion event; there is no per-message or per-packet path (docs/10-performance-playbook.md#5 items 1-4). At 10x scale the cost lands on the server lobby MUC fan-out, not on this file.

## Tests and fixtures

No upstream spec (`Lobby` has no `Lobby.spec.js` in reference/lib-jitsi-meet/modules/xmpp/). Required fixtures, in the `muc/` set: a lobby join presence with `nick` and a second presence with `email`; a muc#user invite addressed to the main room; a self-kick presence; a lobby-destroy presence with the main room jid; a `muc#roomconfig` members-only form result. These gate the `crates/xmpp` lobby plugin port.

## Open questions

1. The exact lobby room jid announcement path (presence child name and shape) has two paths: disco info `muc#roominfo_lobbyroom` (ChatRoom.ts:693) and the `error[type="auth"]>lobbyroom` presence child (ChatRoom.ts:1968); confirm the exact namespace with a stock-capture second pass.
2. Whether `approveAccess` batching of multiple invites in one IQ is required server behavior or just an optimization: resolve by testing our plugin against the stock client (a per-invite split must also work).
