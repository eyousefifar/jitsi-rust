---
id: jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/ExternalAPIPage.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/ExternalAPIPage.kt
lang: kt
loc: 451
kind: source
priority: 1
target: recorder
subsystem: recorder.selenium
status: done
decision: adapt
risk: medium
requirements: []
touchpoints: []
rust_crates: [serde_json, tracing]
perf_items: 1
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/selenium/pageobjects/ExternalAPIPageTest.kt"]
fixtures_needed: ["recorder/recorder-page/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/AbstractPageObject.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/CallPage.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/AppCallPage.kt]]"
  - "[[jibri:src/main/resources/recorder.html]]"
---
## Purpose

The second `CallPage` implementation. Instead of driving the deployed jitsi-meet client, it loads jibri's own bundled `recorder.html` page, which joins the conference through the jitsi-meet external API (`external_api.js`) and exposes a `window.jibriRecorderApi` + `window.jibriPageState` surface. All page state flows through that API; the page object is a thin marshaller for it.

## In the system

Selected by `CallPage.create` when `jibri.selenium.use-external-api` is true (jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/CallPage.kt:72-82). Consumed exactly like `AppCallPage`: `JibriSelenium` joins through it and the status checks poll it every 15 s. The page it loads is `src/main/resources/recorder.html` (jibri:src/main/resources/recorder.html:43-121, which defines `jibriPageState` fields `conferenceJoined`, `apiError`, `localParticipantKicked`, `localParticipantId` and installs `jibriRecorderApi`).

## Behavior notes

1. Visit (:33-81): room name is the last path segment of `callName`, lower-cased (:34). The page is loaded from a temp-file `file://` URL (recorder.html extracted from the classpath once, lazily, delete-on-exit :26, 83-89) because the deployment does not serve it; the deployment origin is passed as `baseUrl` so the page can source `external_api.js` from there (:36-38). `tenant` comes from `url.tenant` with dots mapped to path slashes, falling back to the baseUrl's path when unset (:40-45). Query: `room`, `baseUrl`, optional `tenant`, optional `config` = JSON object built from `urlParams` where `config.a.b=v` strings become nested `{config: {a: {b: value}}}` and values are JSON-parsed when possible (:46-57, 92-125).
2. The join gate (:62-80): wait up to 30 s for `window.jibriPageState.conferenceJoined === true`. If `apiError` becomes non-null the wait throws immediately (IllegalStateException, caught -> false). Timeout -> false -> `JibriSelenium` emits `FailedToJoinCall` (JibriSelenium.kt:395-397).
3. Script timeout is 20 s (:30). Every API call goes through `callRecorderApiAsync` (:133-148): an `executeAsyncScript` that resolves `null` when `window.jibriRecorderApi` is missing or lacks the method, and logs-and-nulls on any throw. Null results therefore mean "API not ready or failed".
4. Counters use `getRoomsInfo()`: main room participant count for `getNumParticipants` (fallback 1) (:180-193); `isCallEmpty` is `<= 1` (:195); jigasi via `p.isJigasi` (:238-252); muted via `audioMuted && videoMuted && !isJigasi` (:299-315). Hidden participants use `getRoomsInfo(true)` and `p.isHidden` (:254-268).
5. `getParticipants` maps main-room participants that have a `userContext.id`, `.name`, or `.email` into `{user: userContext}` (:221-236). This feeds recording metadata (FileRecordingJibriService.kt:230-257).
6. `isIceConnected` reads `getConnectionStats().iceConnected === true`, default false (:270-282). `getBitrates` reads `getConnectionStats().bitrate`, default empty map (:198-207).
7. `isLocalParticipantKicked` reads `window.jibriPageState.localParticipantKicked` (:284-291); the page sets it from its own kicked handling (recorder.html:108).
8. `isVisitor` calls `jibriRecorderApi.isVisitor()` (:317-324). `isLocalAudioMuted`/`isLocalVideoMuted` call the API and default to `true` on error (:326-344). Force-mute calls `isParticipantForceMuted(localId, 'audio'|'video')` with `localId` from `jibriPageState.localParticipantId`, false when absent (:346-364).
9. Mute toggles (:366-418) share `toggleMute`: read current state, optionally guard on required initial state (unmute requires currently muted, :157-164, 380-382), execute `toggleAudio`/`toggleVideo`, then poll the state every 200 ms until it flips — 12 s deadline for unmute, 5 s for mute. Returns strings: `ok ...` on success, `timeout ...` or `error: ...` otherwise. `unmute()` requires `ok` for both audio and video (:151-155).
10. `setTileView` and `raiseHand` are fire-and-forget `executeCommand` calls returning whether the command was dispatched (:209, 420; helper 166-178).
11. Presence is emulated: `addToPresence` delegates to `setParticipantProperties` of a single pair (:422), which is `executeCommand('setParticipantProperties', properties, true)` (:441-450); `sendPresence` is a no-op returning true (:424). So the two-step add-then-send default of the interface collapses into per-key commands.
12. Tracker injection is a no-op returning true (:217-219) — the page tracks participants itself. `getTileLayout` always returns null; the external API cannot read the layout and the conference iframe is cross-origin (:211-215), so a recording driven this way skips the tile-size check.
13. `leave` (:426-439) executes `hangup`, then waits up to 5 s for `jibriPageState.conferenceJoined === false` (the page flips it on `videoConferenceLeft`, recorder.html:103). Timeout -> false.

## Rust design

Decision: **adapt**. Same `CallPage` trait implementation; the transport swaps WebDriver `executeAsyncScript` for CDP `Runtime.evaluate` with `awaitPromise: true` (the API calls are promise-based). `recorder.html` ships as an `include_str!` asset of `crates/recorder`, written to a temp file per process (or served from memory via an interception handler — open question 2). Port facts 1-13 exactly; they are the observable contract with the bundled page. `parseUrlParams`/`setNestedValue` port as a small JSON builder with the same lenient parsing: unparseable values stay strings (:104-108).

Error policy: keep the null-means-not-ready convention (fact 3) as `Option<T>` returns, and keep the direction of every safe default: not-ice-connected, muted, not-force-muted, zero counters.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): one browser round trip per probe, once per 15 s round. Nothing on a data path.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Extract recorder.html to a per-process temp file once (upstream already does this lazily per page object, :26) rather than per session | One file write per process instead of per session | low | Checklist item 1: trivial, but avoids tmp-litter under session churn |

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/selenium/pageobjects/ExternalAPIPageTest.kt`: visit succeeds on `conferenceJoined`, fails on timeout, room/tenant extraction rules including tenant-from-baseUrl fallback (lines 25-71). The tests mock the driver, so the URL-building logic of fact 1 is the real coverage target. Required fixture `recorder/recorder-page/`: the bundled recorder.html plus a recorded external-API session trace (`conferenceJoined`, `getRoomsInfo`, `getConnectionStats` responses) to drive the same assertions without a live deployment.

## Open questions

1. The page sources `external_api.js` from the deployment `baseUrl`; version skew between the bundled page and a newer deployment's API is possible. Resolve by recording an external-API trace fixture from a current release (jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/ExternalAPIPage.kt:36-38). blocked: recording an external-api trace fixture from a current release (jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/externalapipage — not answerable statically in this pass
2. CDP cannot navigate to a `file://` URL from a page restricted context in some configurations (unverified). If blocked, serve recorder.html from the recorder's loopback HTTP listener instead; the page's origin-independence makes this safe. Resolve by testing `Page.navigate` to a temp file in the M7 spike. blocked: testing `page — not answerable statically in this pass

## 