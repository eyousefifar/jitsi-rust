---
id: jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/AppCallPage.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/AppCallPage.kt
lang: kt
loc: 680
kind: source
priority: 1
target: recorder
subsystem: recorder.selenium
status: done
decision: adapt
risk: high
requirements: []
touchpoints: []
rust_crates: [serde_json, tracing]
perf_items: 2
tests_to_port: []
fixtures_needed: ["recorder/join-waits/", "recorder/appcallpage-probes/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/AbstractPageObject.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/CallPage.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/EmptyCallStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/IceConnectionStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/TileSizeStatusCheck.kt]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
---
## Purpose

The `CallPage` implementation that drives the deployed jitsi-meet web client from inside the page: every method is one JavaScript snippet executed against `APP.conference` and `APP.store` (Redux). It defines what jibri waits for before the session counts as joined, and supplies every fact the recurring health checks read.

## In the system

Constructed by `CallPage.create` when `jibri.selenium.use-external-api` is false (jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/CallPage.kt:72-82). `JibriSelenium` calls `visit` during join, `injectParticipantTrackerScript`/`injectLocalParticipantTrackerScript` after joining, then the status checks query it every 15 s (`isCallEmpty`, `getBitrates`, `isIceConnected`, `isLocalParticipantKicked`, and the participant counters via `MediaReceivedStatusCheck`). The class doc states the error contract: script calls may throw when Chrome crashed, and that is intentional — exceptions propagate to the caller (jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/AppCallPage.kt:13-17).

## Behavior notes

1. Join gate (:25-62): after navigation, wait up to 30 s (`WebDriverWait`, polling) for `APP.conference._room.isJoined()` to return true. A script exception returns its message instead of a boolean, which counts as not joined (:32-48). A timeout logs and returns false, which `JibriSelenium` turns into `FailedToJoinCall` (JibriSelenium.kt:395-397). This 30 s poll is the "session is up" observable.
2. `unmute` (sip gateway) unmutes audio then video via `APP.conference.muteAudio(false)`/`muteVideo(false)`; a non-null script result (the caught error message) or a timeout fails that media type (:67-89).
3. Participant counting (:92-111): `getNumParticipants` counts room participants filtered by `PARTICIPANT_FILTER_SCRIPT` = `filter(p => !(p.isHidden() || p.isHiddenFromRecorder()))` (:678) plus 1 for jibri itself. Any script error yields 1 (never 0), so a broken probe looks like "empty call", not "dead call". `isCallEmpty` is `getNumParticipants() <= 1`.
4. Stats (:114-134): `getBitrates` reads `APP.conference.getStats().bitrate`; a string result (error) maps to an empty map.
5. `setTileView` dispatches the raw Redux action `{ type: 'SET_TILE_VIEW', enabled }` because the client exposes no action creator; the client otherwise uses stage view for a recorder (:136-152).
6. `getTileLayout` (:154-177) reads tile count and tile size in one script so a join between two reads cannot mix layouts: `state['features/filmstrip'].tileViewDimensions?.thumbnailSize` and `state['features/base/participants'].remote.size`, returned as `[count, round(width), round(height)]`, else null. Consumers use it to verify the requested tile resolution (TileSizeStatusCheck).
7. Participant tracker injection (:179-232): seeds `window._jibriParticipants` from `room.members` (members with an `identity`; an existing non-empty `nick` overrides `identity.user.name`), then listens on the room for `xmpp.muc_member_joined` (skips hidden, same nick preference) and `xmpp.display_name_changed` (updates the stored name). These are lib-jitsi-meet ChatRoom events (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:1009, 1115). Injection returns false on any error.
8. Local-participant tracker (:234-260): sets `window._isLocalParticipantKicked = false`, then flips it on the `xmpp.kicked` event when `isSelfPresence` (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:1552). `isLocalParticipantKicked` reads the flag; a non-boolean result is false (:350-365).
9. `getParticipants` returns the tracker map's values; non-list results yield an empty list (:263-278). `FileRecordingJibriService` writes this list into metadata.json (jibri:src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt:230-257).
10. Counters (:284-328): `numRemoteParticipantsJigasi` counts `features_jigasi` participants after the hidden filter; `numHiddenParticipants` counts `isHidden() || isHiddenFromRecorder()`; both return 0 on script error.
11. `isIceConnected` (:330-348): `APP.conference.getConnectionState()` lower-cased equals `"connected"`. Non-connected values are logged as warnings. This feeds `IceConnectionStatusCheck`.
12. `numRemoteParticipantsMuted` (:367-395): audio-muted AND video-muted AND not jigasi, after the hidden filter; 0 on error.
13. `isVisitor` reads `state['features/visitors']?.iAmVisitor === true`; error or non-boolean is false (:397-408).
14. Local mute probes (:410-434) default to `true` (muted) on error — the safe direction for the DTMF toggle logic (JibriSelenium.kt:303-345).
15. Force-mute probes (:436-472): AV moderation applies when `avMod.audioModerationEnabled` (or video) is set, the local participant is not a moderator, and `unmuteApproved !== true`.
16. Mute toggles (:474-587) are `executeAsyncScript` calls with a 20 s script timeout. The script subscribes to the Redux store and resolves only when `APP.conference.isLocalAudioMuted()/isLocalVideoMuted()` actually flips: muting waits 5 s, unmuting 12 s (device re-acquisition is slower). Muting prefers `jitsiTrack.mute()` (catchable rejection) and falls back to a `SET_AUDIO_MUTED`/`SET_VIDEO_MUTED` dispatch when no track exists; unmuting always dispatches with `ensureTrack: true`. Timeout returns a diagnostic string with media/track state instead of throwing. The returned string is logged by JibriSelenium (JibriSelenium.kt:312, 320).
17. `raiseHand` (:589-606) toggles: `raisedHandTimestamp = 0` when already raised, else `Date.now()`, via `LOCAL_PARTICIPANT_RAISE_HAND`.
18. Presence (:608-649): `addToPresence` calls `room.addOrReplaceInPresence(key, {value})` with script `arguments`; `sendPresence` calls `room.sendPresence()`. A string result (caught error) means failure.
19. `leave` (:651-672) calls `APP.conference._room.leave()`, then waits up to 2 s for `getNumParticipants() == 1` so the leave promise settles before the browser quits.
20. Every probe wraps its body in try/catch returning the error message, and the Kotlin layer type-checks the result — message strings must never be mistaken for values (e.g. :102-105).

## Rust design

Decision: **adapt** — keep the in-page JavaScript probes verbatim (they are the behavior contract with the deployed jitsi-meet client) and change only the execution transport from WebDriver script execution to CDP `Runtime.evaluate` (async results via `awaitPromise: true`). The injected tracker scripts port unchanged; they target `window`, not Selenium.

Shape: `AppCallPage` struct holding a CDP session handle. Each method maps 1:1 to upstream: embed the same JS as a `const &str`, evaluate, then decode with the same result-type dispatch as facts 3, 10, 11, 14, 20 (number/boolean/string/list). Error policy must match exactly: "probe broken" values (1 participant, 0 counters, muted=true, not-kicked=false) and "probe threw" exceptions propagate to the caller, per the class doc (fact intro). The two `WebDriverWait`s become `tokio::time::timeout` loops with a 30 s join poll and a 2 s leave poll; upstream's WebDriverWait default poll cadence is irrelevant because the condition is a page call, not a sleep — keep deadline semantics only.

`TileLayout` and `Resolution` move to a shared recorder types module (used by TileSizeStatusCheck).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): per-call JS round trips of tens of ms; runs once per join plus once per 15 s poll round. No allocation- or packet-path concerns.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| One combined evaluate per status-check round returning all probe values (counters, ice state, bitrate) in a single JSON object | Cuts ~6 round trips per 15 s round to 1; removes flakiness windows between probes | low | Checklist item 4: each probe is one CDP round trip; consumers (MediaReceivedStatusCheck) read them as one snapshot anyway. Keep per-probe error isolation inside the script so fact 20's error policy survives |
| Keep fact 6's single-script tile read as-is; do not split count and size | Preserves consistency; zero cost | low | Already batched upstream; a port that splits it reintroduces a race the upstream comment explicitly warns about (:154-160) |

## Tests and fixtures

No upstream unit test drives this class (it needs a live page). Required fixtures: `recorder/join-waits/` — a recorded join timeline of `isJoined()`/`getConnectionState()` poll results against a stock jitsi-meet page, used to gate the 30 s join semantics; `recorder/appcallpage-probes/` — canned `Runtime.evaluate` request/response pairs per probe, including the error-message-as-string cases of facts 3, 10, 14, 16. Required for risk: high (docs/11 section 3.1 rule 4).

## Open questions

1. `WebDriverWait` default poll interval (500 ms in Selenium) shapes how quickly a join failure is detected; unverified for this driver setup. Resolve by measuring the fixture join trace; the Rust loop should poll on a similar cadence to keep behavior comparable. blocked: measuring the fixture join trace; the rust loop should poll on a similar cadence to keep behavior comparable — not answerable statically in this pass
2. The `xmpp.muc_member_joined` listener signature `(from, nick, role, hidden, statsid, status, identity)` is version-coupled to the deployed lib-jitsi-meet. Resolve by pinning the minimum supported jitsi-meet version in the fixture and re-checking on upgrades (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:1009). blocked: pinning the minimum supported jitsi-meet version in the fixture and re-checking on upgrades (lib-jitsi-meet:modules/xmpp/chatroom — not answerable statically in this pass

## 