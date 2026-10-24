---
id: jicofo:jicofo/src/main/java/org/jitsi/jicofo/jibri/JibriSession.java
repo: jicofo
path: jicofo/src/main/java/org/jitsi/jicofo/jibri/JibriSession.java
lang: java
loc: 1050
kind: source
priority: 1
target: focus
subsystem: control.jibri
status: done
decision: port
risk: high
requirements: [R-fc-009, R-fc-006]
touchpoints: ["<jibri> (http://jitsi.org/protocol/jibri)", "jitsi:visitors"]
rust_crates: [tokio, tokio-util, quick-xml, metrics, tracing]
perf_items: 2
tests_to_port: ["jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/JibriSessionTest.kt"]
fixtures_needed: ["jibri/"]
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriStats.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/BaseJibri.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriDetector.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriRecorder.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriSipGateway.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriConfig.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/BadRequestPacketExt.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/RecordingParamsPacketExt.java]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/JibriIqHandler.kt]]"
---
## Purpose

One recording, live-streaming, or SIP-gateway session on the focus side, with the full retry state machine (docs/03-control-plane.md#2.1 row "Jibri"; R-fc-009). It caches everything needed to start, tries one `Jibri` instance after another through `JibriDetector`, guards the PENDING phase with a timeout, and reports every transition to its owner. Deeper walk: [JibriSession-notes.md](JibriSession-notes.md).

## In the system

`BaseJibri` implements `StateListener` and routes `<jibri>` IQs into sessions (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/BaseJibri.kt:55, 73). `JibriRecorder` and `JibriSipGateway` construct sessions and call `start()` on the client request path (JibriRecorder.kt:104-117; JibriSipGateway.kt:77-94); `onSessionStateChanged` publishes the status to the MUC. `JibriDetector` supplies `selectJibri`, `instanceFailed`, and offline events (JibriDetector.kt:70, 89, 130-131). The wire dialect is documented in the [jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIq.java] record; the jibri-side peer is the [jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt] record.

## Behavior notes

### Types, statuses, identity

1. Session type derives from fields: `isSIP` -> `SIP_CALL`; blank stream id -> `RECORDING`; otherwise `LIVE_STREAMING` (jicofo:jicofo/src/main/java/org/jitsi/jicofo/jibri/JibriSession.java:256-270).
2. `isActive` is status ON; `isPending` covers UNDEFINED and PENDING (lines 276-288). `sessionId` is client-visible: jibri echoes it in presence so clients can identify the session user (lines 856-867).
3. Recording mode: `sipAddress` set -> UNDEFINED, `streamID` set -> STREAM, else FILE (lines 492-503).

### Start

4. `start()` is synchronized and maps failures to metrics: every failure bumps `session_failed`, and `AllBusy`/`NotAvailable` also bump the no-instance counter (lines 295-313).
5. `startInternal` asks the detector for a jibri; none means `AllBusy` when any instance is connected, `NotAvailable` otherwise (lines 320-335).
6. A send error marks the instance failed and retries with another jibri until `maxNumRetries`, then `InternalServerError` (lines 351-363). `NotRetryable` skips retry entirely — the jibri refused the request itself, so other instances would refuse too (lines 343-350, 971-981).
7. The start IQ carries: action START, session id, app data (JSON), stream id + STREAM mode + YouTube broadcast id, or FILE mode, SIP address, display name, rtcstats flag, room JID, and `supports-bad-request=true` so jibri may refuse synchronously instead of failing asynchronously and triggering doomed retries (lines 550-582, comment 575-578). Room recording params are attached only when at least one attribute is set (lines 511-531). A `TraceParent` extension rides along when a span is active (lines 584-594).
8. `currentJibriJid` is set before the send so the response filter accepts the reply (line 542; filter at 442-445).
9. Response interpretation, in order: null reply (timeout) -> fire-and-forget STOP to that jibri, then `UnexpectedResponse` (lines 602-638); non-JibriIq reply -> `UnexpectedResponse` (639-644); OFF+failure+BUSY -> `OneBusy` (647-651); `bad-request` extension -> `NotRetryable` with the detail string (652-659); failure with `should-retry=false` -> `NotRetryable` (660-665); anything not PENDING -> `UnexpectedResponse` (666-672); PENDING is processed as a status update (line 674).
10. The pending timeout reschedules before every send attempt; `pendingTimeout <= 0` disables it (lines 598, 681-695).

### Stop and status updates

11. `stop` is fire-and-forget by design: remove the detector handler first (so offline events cannot trigger retries), clear the pending timeout, send STOP without waiting, dispatch OFF immediately, then drop state (lines 373-427).
12. `handleJibriStatusUpdate` ignores updates after cleanup or from a non-current jibri, and clears the pending timeout whenever the status leaves PENDING (lines 750-777).
13. On failure with `should-retry` true and retries left, it retries via `retryRequestWithAnotherJibri` (retry counter bump, recursive `start()`, lines 729-734, 794-804). A failed fallback, an exhausted budget, or `should-retry` false/missing dispatch the failure status to the owner and clean up; a missing `should-retry` logs a warning and does not retry (lines 783-829).
14. Clean OFF dispatches and cleans up; ON dispatches only (lines 831-843). Every failure dispatch also bumps `session_failed` (line 248).
15. The pending timeout, while still PENDING, stops the session and injects a synthetic OFF + `FailureReason.ERROR` + retry=true so the normal fallback path runs (lines 873-897).
16. Detector offline events for the current jibri are converted into the same synthetic OFF/ERROR/retry update (lines 1010-1023).
17. Status IQ *requests* from jibri get an empty result IQ; their status payload is processed (lines 460-484).
18. Error taxonomy: `AllBusy`, `InternalServerError`, `NotAvailable`, `UnexpectedResponse`, `NotRetryable(message)`, `OneBusy` (lines 936-989).

## Rust design

One `JibriSession` state machine owned by the `BaseJibri` state, driven by an async `run` task per session, replacing the synchronized methods, the detector callback thread, and the shared scheduled pool. Inputs become enum messages: `Start`, `Stop(terminator)`, `StatusUpdate { from, status, failure_reason, should_retry }` (from IQs and presence), `InstanceOffline(jid)`, `PendingTimeout`. The `currentJibriJid` filter (fact 8) and the cleanup guard (fact 12) become a match on the task state, which also removes the upstream "inconsistent synchronization" TODO (lines 66-68). The retry ladder (facts 6, 13, 15) is one `for attempt in 0..=max_retries` loop around `select + send + await reply`; `tokio::time::sleep` handles replace the `AtomicReference<ScheduledFuture>` dance. `StartException` maps 1:1 to an error enum; keep `NotRetryable(String)` carrying the jibri detail. IQ building stays on `crates/protocol` jibri types; preserve `supports-bad-request`, `TraceParent`, and the recording-params attribute omission rule (fact 7) — all wire-visible.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Replace the blocking `sendIqAndGetResponse` (line 600) with a `oneshot` await | No pooled thread parked per start attempt, including each retry leg | low | Checklist item 3: blocking waits move off the hot path; starts are user-facing and latency-sensitive |
| One `sleep()` handle per session instead of scheduled-pool tasks (lines 687-694) | Fewer pool wakeups; timeouts cancel in O(1) | low | Checklist item 3: per-session timers leave the shared pool; semantics unchanged |

S1-S9 do not apply: this file sends at most a few IQs per user action, never per packet. What breaks first at 10x: many simultaneous start requests each holding a pool thread through a blocking detector select plus a blocking IQ round trip; the async port removes the coupling.

## Tests and fixtures

Port `jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/JibriSessionTest.kt` (start success path, busy, timeout-then-stop, status transitions; it drives sessions with a fake detector and captures IQs, JibriSessionTest.kt:69-188). Fixtures (`jibri/`): a START IQ with stream-id/app-data/room/`supports-bad-request`/`TraceParent` and recording-params variants (present, empty), its PENDING result, a BUSY error result, a `bad-request` result, an OFF status IQ request with `should-retry=false`, and an ON transition. Risk is high; these fixtures are the review gate for R-fc-009.

## Open questions

1. The exact response timeout inside `UtilKt.sendIqAndGetResponse` (line 600) is set elsewhere; the port must match it. Resolve by reading [jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/Util.kt]. resolved: same reply-timeout family: Util.kt:70-76 (sendIqAndGetResponse uses the connection replyTimeout = 15 s, reference.conf:157)
2. Whether `stop()` should also handle a late result IQ that arrives after cleanup; upstream drops it via the null `currentJibriJid` filter (line 444). Confirm no observable difference when porting the message-driven state machine. blocked: port-time confirmation test for late result IQs after cleanup
