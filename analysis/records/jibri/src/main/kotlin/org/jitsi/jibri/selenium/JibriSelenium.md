---
id: jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt
lang: kt
loc: 458
kind: source
priority: 1
target: recorder
subsystem: recorder.selenium
status: done
decision: replace
risk: high
requirements: []
touchpoints: []
rust_crates: [tokio, tracing, serde_json]
perf_items: 2
tests_to_port: []
fixtures_needed: ["recorder/selenium-lifecycle/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/CallStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachine.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/Errors.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/CallPage.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/AppCallPage.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/ExternalAPIPage.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/EmptyCallStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/IceConnectionStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/LocalParticipantKickedStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/MediaReceivedStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/TileSizeStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/CallUrlInfo.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/util/BrowserFileHandler.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/JibriServiceStateMachine.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/RandomUtils.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/SipGatewayJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/StreamingJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/LoggingUtils.kt]]"
---
## Purpose

`JibriSelenium` owns the browser for one recording or SIP-gateway session. It launches Chrome, joins the call page with prepared localStorage credentials, runs the recurring health checks, translates their events into component state, and exposes the in-call operations (presence, tile view, DTMF, participant list). This is the session-up/session-down authority of jibri.

## In the system

Each service constructs one: `FileRecordingJibriService` (jibri:src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt:122-129, with the tile-size extra check at 124-126), `StreamingJibriService` (same shape, :101), and `SipGatewayJibriService` (jibri:src/main/kotlin/org/jitsi/jibri/service/impl/SipGatewayJibriService.kt:75-94, with `emptyCallTimeout = 30 min`, `enableLocalParticipantStatusChecks = true`, an ALSA chrome flag). Services register it as sub-component "Selenium" (JibriSelenium.kt:447), react to its published `ComponentState` (`start()` waits for `Running` to start the capturer, FileRecordingJibriService.kt:199-209), and call `joinCall`, `setParticipantProperties`, `setTileView`, `getParticipants`, and `leaveCallAndQuitBrowser` around the recording. The pjsua DTMF callback routes `*6`/`*7` into `handleDtmfStar6/7` (SipGatewayJibriService.kt:101-113).

## Behavior notes

1. `CallParams` carries call URL info plus optional email, passcode, callStats username override, display name, and extra URL params; its `toString` masks the passcode (jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt:60-96).
2. Defaults: X display from `$DISPLAY` or `:0` (:105); `emptyCallTimeout` from config `jibri.call-status-checks.default-call-empty-timeout` via `EmptyCallStatusCheck.defaultCallEmptyTimeout` (:131); local-participant status checks off (:136).
3. Two hard-coded URL option sets are part of the client-facing contract. `SIP_GW_URL_OPTIONS` (144-155) sets `iAmRecorder`, `iAmSipGateway`, `ignoreStartMuted`, disables analytics/p2p/prejoin/deeplinking, and fakes `devices.videoInput="PJSUA"`. `RECORDING_URL_OPTIONS` (157-169) adds `disableInitialGUM`, `externalConnectUrl=null`, `startWithAudioMuted`, `startWithVideoMuted`, `interfaceConfig.APP_NAME="Jibri"`. These hash-fragment params change how the deployed jitsi-meet client joins; the port must send them unchanged.
4. Launch (:200-223): chromedriver log file defaults to `/var/log/jitsi/jibri/chromedriver.log`, parent dirs created first because chromedriver exits with code 1 when it cannot open its log (:201-207). Chrome flags come from config `jibri.chrome.flags` plus per-session extras (:188, 208-210). Page load timeout is 60 s (:219). The `CallPage` implementation is chosen by config at `CallPage.create` (:220; jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/CallPage.kt:72-82).
5. Join (:350-410), all on the ioPool because every step blocks: build a localStorage map with `displayname`, `email`, `callStatsUserName` (`jibri`, or override, or `MainConfig.jibriId`) (:359-370). With credentials: `xmpp_username_override` = `user@domain`, username suffixed `-{8 random alphanumerics}` when `randomizeUsername` (:371-379). With a passcode: `xmpp_conference_password_override` (:380-382). The map is JSON-serialized, quote-escaped, wrapped in quotes again ("jitsi-meet parses this twice"), then URL-encoded into `appData.localStorageContent`, alongside `config.useHostPageLocalStorage=true` (:384-393; encoder at 452-458 matches JS `encodeURIComponent`). Failure of `visit` or `unmute` emits `FailedToJoinCall`; success starts the recurring checks, injects the participant trackers, stores the call URL, and emits `CallJoined` (:395-404).
6. Recurring checks (:230-281): fixed interval and initial delay of 15 s (:252). Fixed order, and the comment says order matters — empty-call before media, because an empty call also means no media but must not look like an error (:231-233): `EmptyCallStatusCheck`, `MediaReceivedStatusCheck`, `IceConnectionStatusCheck`, then `LocalParticipantKickedStatusCheck` only when enabled, then service extras (:234-242). The first non-null event wins (`asSequence` short-circuit, intentional) (:254-260). Any `TimeoutException` is treated as a hung Chrome; `WebDriverException` while not shutting down means unreachable browser; any other throwable is assumed fatal — all three emit `ChromeHung` (:265-279).
7. State transitions are submitted to the ioPool so the poll task never cancels itself from inside its own thread (:244-251). Each real transition logs and publishes the new `ComponentState` (:222, 225-228).
8. Participant trackers are injected once after joining; the local-participant tracker only when the option is on (:287-292).
9. DTMF `*6`/`*7` (:303-345): if the client is a visitor, raise hand instead of toggling. If not muted, mute. If already muted, check AV-moderation force-mute: force-muted raises a hand to request unmute, otherwise toggle. Every action is a separate page call.
10. `leaveCallAndQuitBrowser` (:414-443): sets `shuttingDown`, cancels the poll task, dumps every available browser log type into the `browser` file logger keyed by call URL (:420-432), calls `callPage.leave()` swallowing errors (:434-438), then quits the driver. The log dump feeds jibri's post-session diagnostics.
11. Browser logs go through a dedicated `java.util.logging` FileHandler ("browser" logger, :446) writing to jibri's log dir (browser logger created at JibriSelenium.kt:446; the java.util.logging FileHandler pattern is JVM-logging-config driven — see the BrowserFileHandler record).

## Rust design

Decision: **replace the mechanism, keep the contract.** docs/06 (recording row, M7) and docs/07 (crates/recorder) scope the recorder but never mention Selenium; nothing pins chromedriver. Upstream already runs a real Chrome (media capture happens inside the browser), so the port drops the WebDriver protocol plus the separate chromedriver process and drives the same Chrome directly over the Chrome DevTools Protocol: page navigation (`Page.navigate`), script execution (`Runtime.evaluate` / `Runtime.callFunctionOn` with `awaitPromise`), browser logs (`Log.entryAdded`, `Runtime.consoleAPICalled`), and `Browser.close`. Selenium here is a thin RPC layer, so no observable behavior depends on it. The selected CDP client crate is an open question (see below).

Shape: a `BrowserSession` actor task owning the CDP connection, with the same public surface as this class: `join_call`, `leave_and_quit`, `add_to_presence`, `send_presence`, `set_participant_properties`, `set_tile_view`, `handle_dtmf_star6/star7`, `get_participants`, and a status broadcast. `CallParams`/`JibriSeleniumOptions` become plain structs with the same defaults (fact 2). The localStorage build (fact 5) ports byte-for-byte: same keys, same double-JSON encoding, same `encodeURIComponent` semantics — a stock jitsi-meet page must see an identical URL. The status-check loop becomes one `tokio::time::interval` (15 s) running the ordered check list on the session task; "submit transitions to another pool" (fact 7) disappears because the loop never cancels itself synchronously. Failure taxonomy of fact 6 maps to CDP errors: evaluation timeout -> ChromeHung, connection closed while not shutting down -> ChromeHung, anything else -> ChromeHung.

`join_call` is async fire-and-forget upstream (ioPool submit, fact 5); keep it a spawned task that emits `FailedToJoinCall`/`CallJoined` through the state machine, so service-side `transitionsTo(Running)` handlers behave identically.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): this code runs per session, not per packet. Costs are browser round trips (tens of ms) and one 15 s timer. At 10x concurrent sessions the browser instances dominate long before this code does.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Run each 15 s poll round as one CDP batched evaluate (the checks currently do 5+ separate page calls per round: JibriSelenium.kt:257-260 plus AppCallPage internals) | 3-5x fewer round trips per poll round; poll rounds stay far under the 15 s period on slow pages | low | Checklist item 4: the per-item syscall is the WebDriver/CDP round trip; batching preserves the exact first-failure-wins order if the combined script returns per-check results in order |
| Replace the two dedicated thread pools (ioPool for blocking page calls, recurringTasksPool for the timer, :247-252, :357) with one session task + `tokio::time::interval` | Removes 2 threads per session; bounded task count | low | Checklist item 3: parked threads per session are pure overhead; the Rust port has no blocking driver calls to hide |

## Tests and fixtures

No upstream unit test covers this class; its behavior is integration-shaped. Required fixture `recorder/selenium-lifecycle/`: a recorded CDP-session trace of one real join — page URL with localStorage params (fact 5), the `isJoined` poll sequence, one status-check round's script calls in order (fact 6), and the leave/log-dump/quit sequence (fact 10). The Rust acceptance test replays the trace against a mock CDP endpoint and asserts the emitted `ComponentState` sequence `StartingUp -> Running -> Finished` and `StartingUp -> Error(FailedToJoinCall)` for a failed visit. Required for risk: high (docs/11 section 3.1 rule 4).

## Open questions

1. Which CDP client crate (`chromiumoxide`, `headless_chrome`, or hand-rolled over `tokio-tungstenite`)? Unverified; decide at M7 design time. It must support `Runtime.callFunctionOn` with `awaitPromise` because both page implementations rely on async script execution. blocked: port design decision (record the choice at implementation time)
2. Upstream starts chromedriver per `JibriSelenium` instance; Chrome reuse across sessions (one browser, navigated per call) would change crash isolation. Resolve by deciding whether jibri's session model keeps browser-per-session; the safe default is browser-per-session, matching upstream (jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt:218, 441). blocked: deciding whether jibri's session model keeps browser-per-session; the safe default is browser-per-session, matching upstream (jibri:src/main/kotlin/or — not answerable statically in this pass
3. `MediaReceivedStatusCheck` and `TileSizeStatusCheck` are separate worklist items; their records must confirm the check-order contract in fact 6. blocked: not answerable from the corpus; needs port-time verification

## 