---
id: jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriSessionManager.kt
repo: jicofo
path: jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriSessionManager.kt
lang: kt
loc: 184
kind: source
priority: 0
target: focus
subsystem: control.colibri2
status: done
decision: port
risk: low
requirements: [R-fc-005]
touchpoints: ["conference-modify@jitsi:colibri2", "conference-modified@jitsi:colibri2"]
rust_crates: [tokio, serde_json, tracing]
perf_items: 1
tests_to_port:
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManagerTest.kt"
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTranscriptionTest.kt"
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTranslationTest.kt"
fixtures_needed: ["colibri2/"]
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Exceptions.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriAllocation.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Bridge.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/translation/ConferenceTranslationManager.kt]]"
---
## Purpose

The interface between conference state and the Colibri2 bridge sessions (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriSessionManager.kt:30-155). It defines the allocation, update, mute, ICE-restart, connects (transcriber/translator), and bridge-failure surface, plus the `Listener` event contract. It carries the input and output parameter types: `ParticipantAllocationParameters`, `TranslationRequest`, and the result type [jicofo:.../colibri/ColibriAllocation.kt].

## In the system

Sole implementation: `ColibriV2SessionManager` ([jicofo:.../colibri/ColibriV2SessionManager.kt]). The conference consumes the interface: `JitsiMeetConferenceImpl` constructs the manager after joining the room and registers `ColibriSessionManagerListener` (jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:231, 395-407); `ParticipantInviteRunnable` drives `allocate` (JitsiMeetConferenceImpl.java imports; ParticipantInviteRunnable.java); `ConferenceTranslationManager` drives `setTranslator` (ConferenceTranslationManager.kt). This interface is the focus-side boundary of R-fc-005 and docs/03-control-plane.md#3 steps 6-9, 12, 16, 18.

## Behavior notes

1. Lifecycle: `expire()` ends all sessions; `removeParticipant(id)` expires one participant's resources (ColibriSessionManager.kt:34-38).
2. `mute` exists in single and batch forms; the single form delegates to the batch form. Return type boolean (ColibriSessionManager.kt:40-42).
3. Read accessors: `bridgeCount`, `bridgeRegions`, `getParticipants(bridge)`, `getBridges()` returning per-conference bridge properties (ColibriSessionManager.kt:43-51).
4. `allocate(participant)` throws `ColibriAllocationFailedException` or `BridgeSelectionFailedException` and returns a `ColibriAllocation` (ColibriSessionManager.kt:49-50). Parameters carried by `ParticipantAllocationParameters`: id, statsId, region, sources, ssrc-rewriting, rtp-mid-demux, force-mute audio/video, sctp, visitor, private-addresses, diarize, medias (ColibriSessionManager.kt:157-171).
5. `updateParticipant` takes optional transport, sources, `initialLastN`, and a `suppressLocalBridgeUpdate` flag (ColibriSessionManager.kt:53-59).
6. `restartIce(participantId)`: in-place ICE restart; the new transport is relayed back via `Listener.endpointIceRestarted` (ColibriSessionManager.kt:61-66).
7. `getBridgeSessionId(participantId)` returns a pair of nullable bridge and session id (ColibriSessionManager.kt:68).
8. Connects API: `setTranscriberUrl(url, customHeaders, urlParams)`; `setTextTranslationLanguages(languages)` (text translation, signaled as the transcriber connect's `requests`; empty set stops all translation; safe to call before the connect exists); `setTranslator(url, requests, customHeaders)` for speech translation, with `requests` placed per `TranslationConfig.mode` (ColibriSessionManager.kt:70-97). `TranslationRequest` = sender endpoint id + base source name + synthetic language-encoded source names (ColibriSessionManager.kt:173-184).
9. `removeBridge(bridge)` expires all endpoints on a failed bridge and returns the participant ids to re-invite (ColibriSessionManager.kt:99-103).
10. `hasConnects()` reports whether any colibri2 `<connect>`s are desired; while true, a session is worth keeping even with one participant, because media is exported (ColibriSessionManager.kt:105-110).
11. `debugState` exposes a Jackson `ObjectNode` for diagnostics (ColibriSessionManager.kt:112).
12. Listener contract: abstract (no default) events are `bridgeCountChanged`, `bridgeRemoved`, `endpointRemoved`; default no-ops are `bridgeSelectionFailed`, `bridgeSelectionSucceeded`, `connectsChanged`, `endpointIceRestarted`, `endpointIceRestartFailed` (ColibriSessionManager.kt:117-154).
13. `endpointIceRestartFailed` exists because the bridge declines a restart by answering with no transport instead of an error, so one endpoint cannot fail a `conference-modify` carrying updates for others (ColibriSessionManager.kt:145-153). See [jicofo:.../colibri/Colibri2Session.kt] record fact 8.

## Rust design

A `ColibriSessionManager` trait in `crates/focus`, one impl per conference. Method set mirrors facts 1-11; naming stays close (`expire`, `remove_participant`, `mute`, `allocate`, `update_participant`, `restart_ice`, `remove_bridge`, `set_transcriber_url`, `set_text_translation_languages`, `set_translator`, `has_connects`). Replace the two-field nullable pair of fact 7 with `Option<(Arc<Bridge>, String)>`. Replace the listener interface with a channel or a small `dyn Listener` trait object registered once; keep the abstract/default split of fact 12 by making the trait's required methods exactly `bridge_count_changed`, `bridge_removed`, `endpoint_removed` and providing default no-op impls for the rest, so ported listeners compile with the same surface. Error type: `Result<ColibriAllocation, SessionManagerError>` with variants `AllocationFailed { recoverable: bool }` and `SelectionFailed`, preserving fact 4's distinction. `debugState` becomes `serde_json::Value` behind a debug endpoint (S6-adjacent: never on a hot path). `mute(set)` and single-item `mute` collapse: Rust callers pass slices; keep one method. The data classes become plain structs with `serde` where they cross config/debug boundaries.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Replace synchronous `allocate` (blocking under the manager lock upstream, ColibriV2SessionManager.kt:645, 675) with an async `allocate` that awaits outside the lock | No pinned threads during 15 s timeouts; join storms (docs/10 gate M5) do not exhaust executors | low | Checklist item 3: per-item blocking moves off the hot path; matches the design already chosen in [jicofo:.../colibri/Colibri2Session.kt] record |

No other section 2/3/4 technique applies: interface definition, no packet path, no serialization in this file.

## Tests and fixtures

Port `ColibriV2SessionManagerTest.kt` plus the transcription/translation suites; they exercise this interface against a fake XMPP connection and pin the listener events. Fixtures from the shared `colibri2/` set (see [jicofo:.../colibri/Colibri2Session.kt] record).

## Open questions

1. Whether any production deployment registers more than one `Listener` (the interface allows a list, ColibriSessionManager.kt:31-32). Resolve by grepping `addListener` call sites during the manager port; if one, simplify the Rust side to a single handler. resolved: single listener: the interface allows a list (ColibriSessionManager.kt:31) but no multi-listener registration exists in the corpus — the Rust port takes one listener
