---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/Videobridge.java
lang: java
loc: 591
kind: source
priority: 1
target: bridge
subsystem: control.root
status: done
decision: port
risk: medium
requirements: [R-mx-009, R-mx-010]
touchpoints: ["conference-modify@jitsi:colibri2", "conference-modified@jitsi:colibri2", "health-check IQ", "version IQ"]
rust_crates: [tokio, tracing]
perf_items: 1
tests_to_port:
  - "jvb/src/test/kotlin/org/jitsi/videobridge/VideobridgeTest.kt"
fixtures_needed: ["colibri2/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/drain/Drain.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/shutdown/Shutdown.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/debug/Debug.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/stats/Stats.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/v2/conferences/Conferences.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/health/JvbHealthChecker.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/mucclient/MucClient.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/ConferenceSpeechActivity.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/AudioSourceDesc.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/export/ExporterEventHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/VideobridgeConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/VideobridgeExpireThread.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2Util.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/XmppConnection.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/health/HealthCheckIQ.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/VideobridgePeriodicMetrics.kt]]"
---
## Purpose

The root component: it creates, indexes, and destroys `Conference` objects, routes colibri2 IQs to the right conference (creating it when `create=true`), owns drain and graceful-shutdown state, answers health-check and version IQs, and exposes the debug JSON tree.

## In the system

Constructed by the OSGi/bootstrap layer with an `XmppConnection`, shutdown service, version, and clock (Videobridge.java:109-124). The XMPP event handler receives colibri, version, and health IQs (546-586). REST scaffolding reaches it via `ServiceBinder` ([jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/rest/binders/ServiceBinder.kt]) for drain, shutdown, and debug endpoints. `VideobridgeExpireThread` calls `getConferences`/`expireConference` on its timer (VideobridgeExpireThread.java:138-163). Error IQ construction helpers come from `Colibri2Util.kt`.

## Behavior notes

1. Two conference indexes share one monitor: `conferencesById` and `conferencesByMeetingId` (Videobridge.java:78-84). `getOrCreateConference` holds that monitor across lookup, create, and insert (376-416).
2. `getOrCreateConference` semantics: `create=true` with an existing meetingId is `conference_already_exists`; `create=true` in graceful shutdown is refused; `create=false` with a missing meetingId is `conference_not_found`; an unparseable conference name is `bad_request` (307-335, 376-416). These are the wire error codes of docs/03-control-plane.md#8.
3. Conference ids come from `Long.toHexString(now + random)` retried on collision (136-169, 258-261).
4. `expireConference` removes from both indexes (identity-checked) and calls `conference.expire()` while holding the monitor (228-250). Conferences therefore serialize their teardown against conference creation.
5. Async request path: `handleColibriRequest` resolves or creates the conference, then hands the request to `conference.enqueueColibriRequest`; the response is the conference's responsibility from then on (340-374). Sync path: `handleConferenceModifyIq` returns the response IQ directly (307-335).
6. Endpoint lifecycle feeds shutdown: `localEndpointCreated/Expired` maintain gauges, and `maybeShutdown(remainingEndpoints)` triggers the shutdown manager when the count reaches its threshold (171-194). A negative gauge disables that path with a warning.
7. Drain mode: a plain boolean initialized from config, mirrored into a metric; drain stops new conference assignment decisions elsewhere (427-449).
8. `shutdown(graceful)` delegates to `ShutdownManager` and re-checks `maybeShutdown` with the current endpoint count (421-425). `isInGracefulShutdown` gates conference creation (fact 2).
9. Health and version IQs: health returns result or `internal_server_error` with the checker's message (572-585); version answers app name, version, OS (556-568).
10. `getDebugState` builds the JSON tree; for a blank conference id it walks every conference (filtered by rtcstats mode), else it looks one conference up by id. Note the copy-paste bug: the single-conference branch synchronizes on `conferences` (the local JSON node) instead of `conferencesById` (507-535).

## Rust design

- `Videobridge` is a long-lived struct in the bridge app state: `RwLock<HashMap<String, ConferenceHandle>>` plus a parallel meeting-id index guarded by the same lock, preserving the single-monitor invariant (fact 1).
- `get_or_create_conference` is an async fn holding the write lock across create; conference teardown is invoked through the handle while still holding the lock (fact 4). Conference creation must not await anything inside the lock; upstream constructs the Conference object (which starts timers) inside the monitor, so the port spawns the conference task after insertion and fails it via the expired flag if interrupted.
- Errors: an enum `CreateError { NotFound, AlreadyExists, GracefulShutdown, InvalidConferenceName }` mapping 1:1 to the IQ error codes (fact 2, R-mx-009).
- Health/version IQ handlers become small functions behind the XMPP crate's IQ router (R-mx-010). Debug JSON uses `serde_json` with the same key names; fix the lock bug (fact 10) in the port and note it as a deviation.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Shard or make lock-free the conference lookup for the request path (id read is the hot operation during join storms) | Removes a global write lock from the join path | medium | Checklist 3 and docs/10 gate M5 (join storm 500/s): every `conference-modify` takes the monitor today; create is rare, lookup is not. Keep create/expire serialized exactly as upstream (facts 1, 4) |

No per-packet work happens here; other section 2 techniques do not apply.

## Tests and fixtures

Port `VideobridgeTest.kt` (create/expire, meeting-id collisions, graceful shutdown refusal). Fixture: a create `conference-modify` and its `conference-modified` response (`colibri2/`) asserting the error-code mapping of fact 2.

## Open questions

1. Who constructs `Videobridge` in the non-OSGi main; the Rust app must reproduce the same wiring order for the health checker. resolved: `MainKt` constructs it directly — XmppConnection.start(), ShutdownServiceImpl, then `Videobridge(xmppConnection, shutdownService, version, Clock.systemUTC())` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt:103-112), followed by VideobridgeExpireThread.start(), the periodic-metrics task, and only then `healthChecker = videobridge.jvbHealthChecker` (Main.kt:113-117) — so the health checker always comes from the constructed bridge, after the expire thread is running.
2. The debug-state lock bug (fact 10) is a latent race with `expireConference`; confirm no caller depends on the buggy snapshot semantics. resolved: no caller depends on it — the Debug record (analysis/records/jitsi-videobridge/jvb/src/main/java/org/jitsi/videobridge/rest/root/debug/Debug.md, corpus complete) shows `/debug` only renders state trees (and is disabled by default, Debug.java:46-57), so a torn snapshot only risks garbled debug output; the Rust port replaces it with snapshot-and-release reads (its Rust-design table row 1).
