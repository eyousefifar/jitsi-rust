---
id: jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConference.java
repo: jicofo
path: jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConference.java
lang: java
loc: 189
kind: source
priority: 1
target: focus
subsystem: control.conference
status: done
decision: adapt
risk: low
requirements: [R-fc-005, R-fc-008, R-fc-009]
touchpoints: ["<jibri> (http://jitsi.org/protocol/jibri)", "<mute> (http://jitsi.org/jitmeet/audio)", "conference-modify@jitsi:colibri2"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/FocusManager.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceStore.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/MuteResult.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/bridgeload/LoadRedistributor.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/JigasiIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/BaseJibri.kt]]"
---

## Purpose

The public contract of one conference, extracted from `JitsiMeetConferenceImpl` as a test seam (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConference.java:33-37). It is the API other services call: participant and visitor counts, bridge queries, mute, jibri requests, endpoint moves, and visitor redirection. The behavior lives in the [jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java] record.

## In the system

One implementation exists: `JitsiMeetConferenceImpl` (JitsiMeetConferenceImpl.java:264). Holders: `FocusManager.conferencesCache` and `ConferenceStore.getConference` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/FocusManager.kt:65, 197; ConferenceStore.kt:26-29), and `LoadRedistributor` for load-based moves (LoadRedistributor.kt:187, 217). Callers of the contract: `JigasiIqHandler` (dial and transcriber checks, JigasiIqHandler.kt:113, 272), the mute IQ handler, and `BaseJibri.handleJibriRequest` routing into the conference (BaseJibri.kt:73).

## Behavior notes

1. The interface extends `XmppProvider.Listener`, so the contract includes XMPP connection events; the implementation stops or reschedules the conference on registration changes (JitsiMeetConference.java:41; JitsiMeetConferenceImpl.java:1216-1262).
2. Query surface: `getParticipantCount` counts visitors too; `getMainRoomJid` is non-null only for breakout rooms; `getVisitorRoomsJids`/`getVisitorCount` expose the visitor state; `getMeetingId` may be null before the room config arrives (JitsiMeetConference.java:47-67).
3. `getBridgeRegions`, `getBridges`, `moveEndpoint`, `moveEndpoints` expose the Colibri2 allocation state for load balancing (lines 79-174). `moveEndpoints` lets the implementation choose which endpoints move (lines 163-171).
4. `handleMuteRequest` is documented as possibly blocking on a bridge response and returns `MuteResult`: `NOT_ALLOWED` for permission failures, `ERROR` for operation failures, `SUCCESS` otherwise (lines 137-151; result type in [jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/MuteResult.java]).
5. `handleJibriRequest` processes a client or jibri `<jibri>` IQ and returns `IqProcessingResult` (`NotProcessed` when unrelated, lines 118-122).
6. `redirectVisitor(visitorRequested, userId, groupId)` returns the visitor node name or throws; `visitorConnectionReset(node)` handles a non-resumed stream to a visitor node (lines 178-186).
7. `setPresenceExtension` lets callers inject arbitrary presence extensions (chatroom2 protocol, line 188).

## Rust design

Not ported as a trait. The Rust conference is a tokio actor; this contract becomes the actor's message enum and query API (see the Impl record's Rust design). The mapping is direct: queries (`get_participant_count`, `get_bridges`, `get_role_for_muc_jid`) become `oneshot` request messages; commands (`mute_all_participants`, `handle_jibri_request`, `move_endpoints`, `redirect_visitor`) become fire-and-report messages. `handle_mute_request` returns the `MuteResult` enum instead of blocking the caller thread. The `XmppProvider.Listener` inheritance dissolves into actor messages from the connection supervisor. Keeping the exact method set here prevents the ported actor API from drifting from the observable surface (debug state, stats, moves) that tests and `LoadRedistributor` rely on.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | An interface has no runtime cost of its own; checklist items 1-5 apply to the implementation record. |

## Tests and fixtures

Upstream tests target this contract through mocks (`ConferenceTest.kt`, listed in the Impl record). Nothing to port from this file itself. No fixtures.

## Open questions

none
