---
id: jibri:src/main/kotlin/org/jitsi/jibri/service/impl/SipGatewayJibriService.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/service/impl/SipGatewayJibriService.kt
lang: kt
loc: 182
kind: source
priority: 1
target: recorder
subsystem: service.impl
status: done
decision: port
risk: medium
requirements: [R-fc-009]
touchpoints: []
rust_crates: [tokio, tracing]
perf_items: 0
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/service/impl/SipGatewayJibriServiceTest.kt"]
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/StatefulJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/JibriServiceFinalizeCommandRunner.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/PjsuaClient.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/SipClient.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/Errors.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/Screen.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/StateUtils.kt]]"
---
## Purpose

Joins a web call with Chrome and a SIP call with pjsua, then bridges audio and video between the two (jibri:src/main/kotlin/org/jitsi/jibri/service/impl/SipGatewayJibriService.kt:57-61). It owns the two subcomponents, wires their states into the service state machine, and runs the SIP finalize script on stop.

## In the system

Only `JibriManager.startSipGateway` constructs it, after validation and `prepareScreen(null)` (jibri:.../JibriManager.kt:231-252). The class comment states the deployment contract: ffmpeg daemons already capture each X display into video devices that selenium (display :0) and pjsua (display :1, PjsuaClient.kt:51) read (SipGatewayJibriService.kt:127-134). It extends `StatefulJibriService`, which attaches the state machine and forwards subcomponent states to the manager (StatefulJibriService.kt:26-48). `JibriSelenium.md` records the selenium side of this pairing (options at lines 75-92); `Screen.md` records the screen preparation that must happen first.

## Behavior notes

1. `SipGatewayServiceParams` carries call params, optional XMPP login, and `SipClientParams` (jibri:.../SipGatewayJibriService.kt:39-53). `callLoginParams` may be null, so registration-free SIP dialing is possible (47).
2. Display name fallback chain for the Chrome client: request display name, else SIP address local part, else `sipClientParams.displayName` (lines 78-84).
3. Selenium options: `emptyCallTimeout = 30 min`, `extraChromeCommandLineFlags = ["--alsa-input-device=plughw:1,1"]`, `enableLocalParticipantStatusChecks = true` (lines 88-90). The ALSA flag binds Chrome's capture to the audio loopback device that the ffmpeg daemon feeds.
4. The pjsua DTMF callback routes `*6` and `*7` to `jibriSelenium.handleDtmfStar6/7` (lines 101-113; JibriSelenium.kt:303, 325). This is the mute/ask-to-unmute control path for the SIP side.
5. Subcomponents register under the fixed ids "Selenium" and "Pjsua" (lines 123-124; JibriSelenium.kt:447, PjsuaClient.kt:69).
6. `start()` joins the call with `SIP_GW_URL_OPTIONS + extraUrlParams`, the login params, the passcode, and `unmute = true` (lines 136-143). `SIP_GW_URL_OPTIONS` is a hard-coded client contract including `devices.videoInput="PJSUA"` (JibriSelenium.kt:143-155).
7. Auto-answer mode starts pjsua first and waits for selenium; normal mode waits for selenium `Running` and then starts pjsua (lines 147-158). `whenever(...).transitionsTo(Running)` installs a one-shot handler (StateUtils.kt:35-46). If selenium never reaches Running, pjsua never starts.
8. After selenium runs, `addSipMetadataToPresence` writes `sip_address = "$scheme:$address"` into participant presence, using the scheme/address split helpers (lines 162-174; SipClient.kt:90-109). Any failure publishes `ComponentState.Error(ErrorSettingPresenceFields)` (Errors.kt:26).
9. `stop()` cancels `processMonitorTask`, stops pjsua, leaves the call, and runs the finalize script `/opt/jitsi/jibri/finalize_sip.sh` (lines 176-181; script path fixed at line 55).
10. `processMonitorTask` is declared and cancelled but never assigned in this file (lines 120, 177). It is dead code as of this tree; the port must not invent monitoring here.
11. The gateway runs the finalize script on stop; whether it consumes the recording pipeline is `unverified` (no Sink use in this service) while its stop order inverts the start order: SIP client first, browser second (lines 176-181).

## Rust design

`struct SipGatewayService` in `crates/recorder/src/service`, one of the three `JibriService` implementations behind the same async trait. Fields: `params`, `selenium: JibriSelenium`, `sip: PjsuaClient`, `finalizer: FinalizeCommandRunner`. Replace the callback-based `whenever` with awaiting the selenium state watch: `selenium.wait_until_running().await` then `sip.start().await`, which removes the silent no-start hazard in fact 7 for new code while keeping the observable order (auto-answer starts SIP first).

DTMF becomes a `tokio::sync::mpsc` channel: the pjsua FIFO reader task sends parsed commands; the service task maps `*6`/`*7` to selenium calls (fact 4). Presence metadata failure maps to the same session-scope error event (fact 8), so the manager's stop-on-error contract is unchanged (JibriManager.kt:267-282, per StatefulJibriService.md).

Drop the dead monitor field (fact 10). Keep stop order: sip stop, browser leave, finalize (fact 9). Finalize stays log-only on failure per the finalizer record.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Control-plane orchestration only; no media passes through this file (facts 3, 6-11 are process and state coordination). Checklist items 1-5 target per-packet costs |

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/service/impl/SipGatewayJibriServiceTest.kt` (207 loc). It builds the service with a `PjsuaClientMockHelper` (lines 186-204) and asserts the joined URL params, the auto-answer start order, and the DTMF routes. The Rust tests need a fake pjsua script and a fake Chrome driver seam in `JibriSelenium`; the `sip/` fixture set must include a captured `*6` FIFO line before the DTMF port passes.

## Open questions

1. Whether the 30-minute empty-call timeout belongs in this service or in selenium in the port (fact 3); the option is selenium-owned. Resolve when writing the `JibriSelenium` port module. blocked: deferred by design — resolve writing the `jibriselenium` port module
2. The deployed finalize_sip.sh and pjsua.sh scripts live outside the tree (line 55; PjsuaClient.kt:50). Confirm their contracts from the jibri container image before M7. blocked: needs live capture or deployment survey — not statically answerable

## 