---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManager.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManager.kt
lang: kt
loc: 171
kind: source
priority: 1
target: focus
subsystem: control.roles
status: done
decision: port
risk: medium
requirements: [R-fc-007, R-fc-002]
touchpoints: []
rust_crates: [tokio]
perf_items: 1
tests_to_port:
  - "jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManagerTest.kt"
fixtures_needed: ["muc-presence/"]
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoom.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomListener.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMember.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/MemberRole.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AbstractAuthAuthority.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AuthenticationAuthority.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManagerTest.kt]]"

---
## Purpose

`ChatRoomRoleManager` grants MUC ownership in a room. Two modes: `AutoOwnerRoleManager` elects one owner among eligible members; `AuthenticationRoleManager` grants ownership to every authenticated user (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManager.kt:28-31, 58-62, 116-121).

## In the system

`JitsiMeetConferenceImpl.joinTheRoom` picks the mode: `AuthenticationRoleManager` when an auth authority exists, else `AutoOwnerRoleManager` when auto-owner is enabled and the room is not a breakout room; it registers the manager as a chat-room listener and calls `grantOwnership` (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:621-635). Stop removes the listener and unregisters auth listeners (jicofo:.../JitsiMeetConferenceImpl.java:765-768; jicofo:.../ChatRoomRoleManager.kt:166). Role changes arrive through `ChatRoomListener.localRoleChanged` (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomListener.kt) and the grant is `ChatRoomImpl.grantOwnership` (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt:551).

## Behavior notes

1. All grants run on a shared unbounded `PacketQueue<Runnable>` serviced by the IO pool, so grant decisions are serialized per manager (jicofo:.../ChatRoomRoleManager.kt:46-55).
2. `memberLeft` and `memberKicked` funnel into one hook; only `AutoOwnerRoleManager` uses it (jicofo:.../ChatRoomRoleManager.kt:36-39, 72-78).
3. Auto-owner election: prefer a non-jibri, non-jigasi member that already has owner rights; else grant ownership to the first non-jibri/jigasi non-visitor member (jicofo:.../ChatRoomRoleManager.kt:89-107). Election re-runs when the owner leaves, when a member joins while ownerless, when `grantOwnership` is called, and when the local role changes to owner-capable (jicofo:.../ChatRoomRoleManager.kt:65-87).
4. If the local (focus) role loses owner rights, both managers log an error and stop granting (jicofo:.../ChatRoomRoleManager.kt:80-87, 146-153).
5. Authentication mode grants ownership to members with an auth session, on authentication events, on join (moderator reload case), on `grantOwnership`, and on local role change (jicofo:.../ChatRoomRoleManager.kt:123-164).
6. `AuthenticationRoleManager.stop` removes its auth listener; the base `stop` is a no-op, so auto-owner needs no teardown (jicofo:.../ChatRoomRoleManager.kt:41, 166).
7. Identity comparison in auto-owner is reference equality against the tracked owner member (jicofo:.../ChatRoomRoleManager.kt:72-74).

## Rust design

One role-manager task per chat room with an ordered command queue (replaces fact 1's PacketQueue; commands from chat-room events and auth events). State: `owner: Option<MemberKey>` for auto-owner. Election is a pure scan over the member snapshot (fact 3). Grants call the room actor's `grant_ownership`, which sends the MUC role change. Authentication events subscribe via the authority's listener registry (fact 5) and must be detached on stop (fact 6). Keep jibri/jigasi and visitor exclusions exact; they are wire-visible (who becomes owner changes presence roles clients see).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep the owner's member key instead of scanning for the current owner on every event; coalesce election requests while one election is queued | Removes repeated O(n) scans during join storms | low | Checklist item 3: every member join/leave triggers election checks (facts 2-3); a 500-member join storm re-scans per event |

## Tests and fixtures

Port `ChatRoomRoleManagerTest.kt` (election preference, owner-left re-election, authenticated grants, local-role guard, stop). Fixtures (`muc-presence/`): MUC presence carrying role/affiliation for the focus and members, and the role-change presence that grants ownership. Risk medium.

## Open questions

1. Whether `memberJoined` in auto-owner must also handle the case where the new member is a better owner than the current one (upstream keeps the current owner, fact 3). Confirmed by code; test must pin it. resolved: self-answered in the record: confirmed by code, the test must pin it (upstream keeps the current owner)
