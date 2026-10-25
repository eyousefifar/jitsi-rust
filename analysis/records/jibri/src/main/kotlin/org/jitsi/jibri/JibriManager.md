---
id: jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/JibriManager.kt
lang: kt
loc: 369
kind: source
priority: 1
target: recorder
subsystem: recorder.core
status: done
decision: port
risk: high
requirements: [R-fc-009]
touchpoints: ["jibri@http://jitsi.org/protocol/jibri"]
rust_crates: [tokio, tracing, metrics]
perf_items: 2
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/JibriManagerTest.kt"]
fixtures_needed: ["jibri/"]
links:
  - "[[jibri:src/main/java/org/jitsi/jibri/RecordingSinkType.java]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/Main.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/StreamingJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/SipGatewayJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/StartRequestValidator.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/Screen.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/JibriStatusManager.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentStates.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/StatusPublisher.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/TaskPools.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/config/JibriConfig.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/error/BadRequest.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/JibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/RecordingParams.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/health/JibriHealth.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/metrics/JibriMetrics.kt]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_cleanup_backend_services.lua]]"
---
## Purpose

`JibriManager` owns the single active recording service and its busy/idle lifecycle (jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt:82-93). It validates start requests, prepares the X screen, constructs one of the three services, runs a usage timeout, translates service errors into health/busy status, and returns to idle (or `EXPIRED` in single-use mode).

## In the system

`Main` constructs it and subscribes its statuses into `JibriStatusManager` (jibri:src/main/kotlin/org/jitsi/jibri/Main.kt:58-73). `XmppApi` and `HttpApi` are the two front doors; both call `startFileRecording`/`startStreaming`/`startSipGateway`, `stopService`, `busy`, `executeWhenIdle` (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:438-493, 402; jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt:210-259, 137). `Main` calls `executeWhenIdle` for config-change and graceful-shutdown exits (jibri:src/main/kotlin/org/jitsi/jibri/Main.kt:107-122). It extends `StatusPublisher<Any>` because it publishes two status kinds (jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt:87-93).

## Behavior notes

1. One service at a time. `busy()` is `currentActiveService != null` (jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt:348-349). All public methods are `@Synchronized` on the instance (jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt:170-361).
2. Start request order: validate first (refuse with `BadRequestException` and a `badRequest` metric), then `throwIfBusy` (throws `JibriBusyException`, counts `requestWhileBusy`) (jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt:142-164, 177-178, 214-216, 236-237). Validation before the busy check means a doomed request never costs an instance (jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt:139-141).
3. `prepareScreen` sets the X resolution before Chrome starts. On `XrandrException` it publishes `ComponentHealthStatus.UNHEALTHY` and rethrows, so the instance refuses later sessions too (jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt:123-136).
4. `startService` publishes `ComponentBusyStatus.BUSY`, registers the caller's status handler, then adds the manager's own handler (jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt:254-266). The manager's handler: `Error` with `ErrorScope.SYSTEM` counts an error metric, publishes `UNHEALTHY`, and stops the service; any `Error` stops the service; `Finished` also stops it (jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt:266-286).
5. The service starts asynchronously on `TaskPools.ioPool` (jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt:302-304). So a start call returning means "accepted", not "running" (jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt:108-110).
6. `usageTimeoutMinutes != 0` schedules a stop on the recurring pool; the task handle is cancelled on stop (jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt:290-301, 325).
7. `stopService` is idempotent: a null active service just logs (jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt:312-322). It blocks until the service stops (jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt:326-327), then restores the screen, runs the pending idle func, and publishes `EXPIRED` (single-use mode) or `IDLE` (jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt:330-340).
8. `executeWhenIdle` runs the function now when idle, otherwise stores it in the single `pendingIdleFunc` slot; a second registration overwrites the first (jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt:354-361).
9. `getSinkType` maps `StreamingJibriService` to `GATEWAY`, not `STREAM` (jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt:364-368). The stop metric is tagged with this value (jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt:323), while start used `STREAM` (jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt:224). This looks like an upstream bug; see Open questions.
10. Recurring idempotence of stop: a service finishing by itself triggers `stopService` from the status handler, and an external stop triggers the service `Finished`, so double calls are expected and guarded (jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt:276-282, 313-320).

## Rust design

One `JibriManager` task behind an `mpsc::Sender<Command>`, with `Command::{StartFile, StartStream, StartSip, Stop, ExecuteWhenIdle, Busy{reply}}`. A single task replaces the `@Synchronized` decorators and gives an ordering upstream only gets from the instance lock (jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt:152-157). API: `start_file(...)` etc. send a command and await a `oneshot<Result<StartAccepted, StartError>>`, where `StartError::{Busy, BadRequest(detail), Internal}` maps to facts 2 and the `XmppApi`/`HttpApi` error paths.

The active service is a spawned tokio task owning its child processes (`tokio::process::Child` for ffmpeg and the browser driver), so "stop blocks until stopped" (fact 7) becomes awaiting the service task's join handle after sending `Stop`. Service status flows back as `mpsc` messages into the manager task, which applies fact 4's handler logic (SYSTEM error -> unhealthy + stop; Finished -> stop).

Statuses publish through a `tokio::sync::watch` channel of a `JibriStatus` enum (`Busy(BusyStatus)`, `Health(HealthStatus)`), consumed by `Main`'s wiring (jibri:src/main/kotlin/org/jitsi/jibri/Main.kt:59-86). The usage timeout is `tokio::time::sleep_until` in an `AbortHandle`, aborted on stop (fact 6). `executeWhenIdle` becomes a queue of pending functions, fixing the single-slot overwrite of fact 8; upstream callers never register two at once, so the change is safe.

Keep the screen-prepare failure semantics (fact 3): an `xrandr` failure latches health to unhealthy and rejects starts until restart. External processes stay external (ffmpeg, chrome), matching docs/07 section 3's `recorder` crate as the jibri equivalent orchestrator.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Single manager task with async command channel | Removes one parked `ioPool` thread per running service and the blocking `stop()` thread park (jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt:302-327) | low | Checklist item 3: blocking service start/stop moves off threads onto tasks |
| Reuse the constructed service params without re-resolving the recording profile | One lookup per request instead of two on the accepted path (jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt:183-184) | low | Checklist item 1: control plane, per-message; micro |

Checklist (docs/10#5): 1. allocations: per request, small; fine. 2. copies: none of payload data. 3. locks: one instance mutex for the whole stop duration (fact 7) — a stop can block a concurrent `busy()` probe for seconds; the task model removes this. 4. syscalls: child process spawn/kill only. 5. at 10x: N/A, one service per instance by design. 6. techniques: async state machine; no packet-path technique applies.

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/JibriManagerTest.kt` (busy rejection, idle-callback behavior). Add a port-level test for fact 4's handler matrix (SYSTEM vs SESSION error, Finished, double stop). Fixture `jibri/`: one start-service request JSON and one JibriIq start/stop XML pair, shared with the XmppApi/HttpApi records, as the risk:high gate.

## Open questions

1. Fact 9: is streaming's `GATEWAY` stop tag intentional (statsd dashboards keyed on it)? Resolve by checking statsd dashboard definitions in docker-jitsi-meet/grafana before changing the port. Keep upstream behavior until confirmed. blocked: checking statsd dashboard definitions in docker-jitsi-meet/grafana before changing the port — not answerable statically in this pass
2. `Screen`/xrandr behavior is not in this batch's files (`service/Screen.kt` is). Confirm its failure modes when that record is written. blocked: not answerable from the corpus; needs port-time verification

## 