---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandler.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandler.kt
lang: kt
loc: 184
kind: source
priority: 1
target: focus
subsystem: control.iq
status: done
decision: port
risk: medium
requirements: [R-fc-008]
touchpoints: ["`mute`"]
rust_crates: [tokio, tracing, quick-xml]
perf_items: 1
tests_to_port:
  - "jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandlerTest.kt"
fixtures_needed: ["mute-iq/"]
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/AbstractIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/MuteResult.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/AbstractMuteIq.java]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandlerTest.kt]]"

---
## Purpose

Three handlers (`AudioMuteIqHandler`, `VideoMuteIqHandler`, `DesktopMuteIqHandler`) serve the three mute namespaces on the client connection. They resolve the conference, run the policy check in `handleMuteRequest`, and on success notify the muted participant with a mute IQ from the actor (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandler.kt:36-103, 107-168).

## In the system

`XmppServices` registers the three handlers on the client connection only (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt:110-112). The policy lives in `JitsiMeetConferenceImpl.handleMuteRequest` (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:1670-1739). `MuteResult` (SUCCESS/NOT_ALLOWED/ERROR) is the response taxonomy (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/MuteResult.java). Wire shape: docs/04-protocol-reference.md `<mute>` (`http://jitsi.org/jitmeet/audio|video|desktop`).

## Behavior notes

1. Registration: element `mute` for all three, differing namespaces per media type, set type, sync mode, client connection (jicofo:.../MuteIqHandler.kt:40-46, 63-69, 86-92).
2. Missing `mute` flag or `jid` attribute is `bad_request`; the code avoids `toXML()` because it throws when `mute` is absent (jicofo:.../MuteIqHandler.kt:107-115).
3. Unknown conference or conference without a chat room is `item_not_found`; the conference is resolved from the IQ's `from` bare JID (jicofo:.../MuteIqHandler.kt:117-125).
4. The policy check and response send run on the chat room's task queue (`queueXmppTask`), serializing mute work per room (jicofo:.../MuteIqHandler.kt:127).
5. Result mapping: SUCCESS sends the result IQ, then, when the muter is not the muted JID, a set-type mute IQ to the target with `actor` set (jicofo:.../MuteIqHandler.kt:130-142). NOT_ALLOWED maps to `not_allowed`, ERROR to `internal_server_error` (jicofo:.../MuteIqHandler.kt:145-157). Exceptions answer `internal_server_error` (jicofo:.../MuteIqHandler.kt:159-164).
6. The handler always answers `AcceptedWithNoResponse` synchronously; the queued task sends the real reply later (jicofo:.../MuteIqHandler.kt:127-167).
7. `createMuteIq` selects the IQ class per media type; only audio/video/desktop are supported (jicofo:.../MuteIqHandler.kt:179-184).

## Rust design

One router arm per media type, sharing a generic `handle_mute(iq, media_type)` function. The queued task becomes an ordered command to the conference actor; the actor performs policy, updates Colibri force-mute state (via the conference record), and returns the outcome, after which the router sends the IQ response and the notification to the target (facts 4-5). Keep the `bad_request`/`item_not_found`/`not_allowed`/`internal_server_error` mapping exact. `crates/protocol` defines `MuteIq` per namespace.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Avoid the extra task-hop for the self-mute case (requester == target); answer inline when the actor owns the decision | One channel hop and one wakeup saved per self-unmute | medium | Checklist item 3: unmute-by-user is the common case (each unmute click); must preserve per-room ordering with other queued operations, hence medium risk |

## Tests and fixtures

Port `MuteIqHandlerTest.kt`. Fixtures (`mute-iq/`): set mute audio IQ (remote), result, actor notification IQ to the target, NOT_ALLOWED and ERROR responses, and the desktop variant. Risk medium; fixtures are the gate.

## Open questions

1. Whether the mute notification IQ to the target must be sent before or after the result IQ; upstream sends the result first (fact 5). Preserve that order in the port. resolved: order pinned by fact 5 (result IQ first, then the notification); port preserves it — no open question remains
