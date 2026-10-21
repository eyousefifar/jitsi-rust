---
id: jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/CallPage.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/CallPage.kt
lang: kt
loc: 83
kind: source
priority: 1
target: recorder
subsystem: recorder.selenium
status: done
decision: adapt
risk: medium
requirements: []
touchpoints: []
rust_crates: [tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/EmptyCallStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/IceConnectionStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/LocalParticipantKickedStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/AppCallPage.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/ExternalAPIPage.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/CallStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/MediaReceivedStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/TileSizeStatusCheck.kt]]"
---

## Purpose

The `CallPage` interface: the full in-call capability set jibri needs from a browser page, independent of how the page is driven. It also picks the implementation from config.

## In the system

`JibriSelenium` builds its page object once via `CallPage.create(driver)` at launch (jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt:220). Implementations: `AppCallPage` (drives the deployed jitsi-meet client) and `ExternalAPIPage` (drives the bundled recorder page over the external API). Every status check takes a `CallPage` (jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/CallStatusCheck.kt:15).

## Behavior notes

1. The interface has 25 operations, grouped: navigation and join (`visit`, `unmute`), counters (`getNumParticipants`, `isCallEmpty`, `numRemoteParticipantsJigasi`, `numHiddenParticipants`, `numRemoteParticipantsMuted`), health probes (`isIceConnected`, `isLocalParticipantKicked`), local media state (`isLocalAudioMuted`, `isLocalVideoMuted`, `isAudioForceMuted`, `isVideoForceMuted`, `toggleAudioMute`, `toggleVideoMute`, `raiseHand`, `isVisitor`), participant/presence (`injectParticipantTrackerScript`, `injectLocalParticipantTrackerScript`, `getParticipants`, `addToPresence`, `sendPresence`), layout and stats (`setTileView`, `getTileLayout`, `getBitrates`), and teardown (`leave`) (jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/CallPage.kt:32-70).
2. `setParticipantProperties` has a default implementation: add each key/value to presence, then send once (:55-58). Callers use it for `session_id` and `mode` presence fields (jibri:src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt:203-209).
3. `getTileLayout` returns null when unreadable; the doc says the caller checks that the client delivered the requested tile resolution (:66-70).
4. The factory reads `jibri.selenium.use-external-api` (default false) and returns `ExternalAPIPage` or `AppCallPage` (:72-82). The choice is per process, made once per driver at construction.
5. `TileLayout(tileCount, tileSize)` bundles count and size on purpose: they are only meaningful together (:26-30).

## Rust design

A `trait CallPage` with the same operations (async), default-implementing `set_participant_properties` exactly as fact 2. Two implementations, `AppCallPage` and `ExternalApiPage`, selected once per session from config `jibri.selenium.use-external-api` by a `CallPage::create`-equivalent factory in `crates/recorder`. The trait is the seam that keeps the JibriSelenium-layer logic (checks, DTMF, lifecycle) independent of the driving mechanism, so preserve it even though Selenium disappears. `TileLayout` becomes a struct `{ tile_count: u32, tile_size: Resolution }`.

## Performance opportunities

None applies. An interface declaration sits on no data path; dynamic dispatch per 15 s poll round is irrelevant.

## Tests and fixtures

No upstream test targets the interface itself. The `setParticipantProperties` default (fact 2) is exercised indirectly by `ExternalAPIPageTest` (jibri:src/test/kotlin/org/jitsi/jibri/selenium/pageobjects/ExternalAPIPageTest.kt) and the service flows. A Rust unit test should assert the default method's add-then-send ordering against a recording mock; the selection config (fact 4) gets one test per branch once both implementations exist.

## Open questions

none.
