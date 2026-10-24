---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/translation/ConferenceTranslationManager.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/conference/translation/ConferenceTranslationManager.kt
lang: kt
loc: 133
kind: source
priority: 1
target: focus
subsystem: control.conference
status: done
decision: port
risk: medium
requirements: [R-fc-005]
touchpoints: ["conference-modify@jitsi:colibri2", "Jingle (XEP-0166)"]
rust_crates: [tracing]
perf_items: 1
tests_to_port:
  - "jicofo/src/test/kotlin/org/jitsi/jicofo/conference/translation/TranslationSourceManagerTest.kt"
fixtures_needed: ["colibri2/"]
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/translation/TranslationSourceManager.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriSessionManager.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMap.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/Source.kt]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_audio_translation_component.lua]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/TranslationConfig.kt]]"
---
## Purpose

Applies live-translation requests to one conference. It maintains the synthetic audio `Source`s in the conference source map, signals their delta to the bridges, and drives the translator `<connect>` on the Colibri session manager. All side effects live here; the pure naming and SSRC logic lives in [jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/translation/TranslationSourceManager.kt].

## In the system

Constructed once per conference by `JitsiMeetConferenceImpl` with the shared `ValidatingConferenceSourceMap` (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:276, 336). `setRequests` is called when room metadata changes (3095); `reapply` is called after colibri initialization (413) and after each source add/remove/accept path (1482, 1521, 1561, 1600). Downstream it calls `colibriSessionManager.updateParticipant` and `setTranslator` (ConferenceTranslationManager.kt:102-113; ColibriSessionManager.kt:93).

## Behavior notes

1. `setRequests` stores the request map and per-room custom connect headers, then applies (jicofo:.../ConferenceTranslationManager.kt:54-64). Headers are kept so later reapplies reuse the last value (51).
2. `apply` is a no-op until both the colibri session manager and the meeting id exist; `JitsiMeetConferenceImpl` reapplies once colibri is ready (lines 71-75; JitsiMeetConferenceImpl.java:409-413).
3. Synthetic sources are owned by the sender endpoint: per sender, the manager diffs existing synthetic sources in the conference map against the desired set and applies remove-then-add deltas through `ValidatingConferenceSourceMap.tryToRemove`/`tryToAdd` (lines 79-99). Failures are logged per sender and do not abort the loop (96-98).
4. Only senders with a changed delta are signaled to the bridges via `updateParticipant(sender, sources=...)` (lines 101-104).
5. The translator URL comes from `TranslationConfig.getUrl(meetingId)`; an empty result disables the translator (url=null) (lines 108-113). `TranslationRequest(sender, baseName, sorted source names)` goes to `setTranslator`, and the colibri layer picks per-source vs single-bridge placement (106-113).
6. `baseName(sender)` is the sender's first non-synthetic audio source name, falling back to the deterministic `Source.nameForIdAndMediaType(sender, AUDIO, 0)` when unnamed (lines 121-127).
7. `ssrcInUse` scans all conference sources for a non-synthetic SSRC collision (lines 129-132).

## Rust design

Fold into the conference actor as a `TranslationState` module (no separate lock; the actor owns it, replacing `@Synchronized`). Fields: `requests: BTreeMap<String, Vec<String>>`, `custom_headers: Option<BTreeMap<String,String>>`. `apply` mirrors the delta algorithm: compute desired synthetic sources via `TranslationSourceManager`, diff against the actor's source map, mutate through the validating map, and emit colibri messages on an internal queue (`UpdateParticipantSources`, `SetTranslator`). Error handling keeps upstream's per-sender tolerance: a failed delta logs and continues (fact 3).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep upstream's delta-only bridge signaling (fact 4) and diff in place instead of materializing `existingSynthetic` sets per sender each apply (line 82) | Removes one allocation pass per sender per apply | low | Checklist item 1: `reapply` runs on every source add/remove (JitsiMeetConferenceImpl.java:1482-1600), so each join walks all senders once |

No packet-path technique applies. What breaks first at 10x scale: `ssrcInUse` scans the whole conference per minted SSRC (fact 7); acceptable because mints only happen on new language requests, but the port should keep an SSRC index if profiles show it.

## Tests and fixtures

Port `TranslationSourceManagerTest` (naming, SSRC stability, pruning) for the pure layer. The side-effect layer needs a `colibri2/` fixture: a `conference-modify` carrying a translator `<connect>` with url, headers, and `TranslationRequest` source names, plus the synthetic-source endpoint update.

## Open questions

1. Whether `TranslationConfig.getUrl` per meeting id can be null while requests are non-empty (partially enabled translation); resolve when porting `TranslationConfig`. resolved: the TranslationConfig record is in the corpus — resolve there (corpus complete)
