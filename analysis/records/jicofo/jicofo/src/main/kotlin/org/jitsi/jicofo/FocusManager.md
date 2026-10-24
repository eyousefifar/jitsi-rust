---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/FocusManager.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/FocusManager.kt
lang: kt
loc: 400
kind: source
priority: 2
target: focus
subsystem: control.conference
status: done
decision: port
risk: medium
requirements: [R-fc-003, R-fc-010]
touchpoints: ["<conference> (http://jitsi.org/protocol/focus)"]
rust_crates: [tokio, serde_json, tracing]
perf_items: 1
tests_to_port: ["jicofo/src/test/kotlin/org/jitsi/jicofo/FocusManagerTest.kt", "jicofo/src/test/kotlin/org/jitsi/jicofo/bridge/BridgePinTest.kt"]
fixtures_needed: ["focus-iq/"]
links:
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConference.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceStore.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ConferenceMetrics.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorsManager.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorConnectionMonitor.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/TaskPools.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/metrics/JicofoMetricsContainer.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt]]"
---
## Purpose

The conference lifecycle driver: it owns the set of live `JitsiMeetConference`s, creates and deregisters them, enforces global meeting-ID uniqueness, manages bridge-version pinning, fans out connection events, and publishes aggregate metrics and stats (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/FocusManager.kt:42-52).

## In the system

`JicofoServices` constructs it at startup and wires it everywhere: as client-connection listener (registration changes), as the `conferenceStore` implementation, as `focusManager` for the conference IQ handler and health checker, and into `LoadRedistributor` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt:63-89). `ConferenceIqHandler` calls `getConference`, `conferenceRequest`, and `hasBreakoutRooms` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt:140, 171, 267). `XmppServices`/`VisitorConnectionMonitor` route visitor-node resets through it (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt:65). The per-conference state machine it creates lives in `JitsiMeetConferenceImpl`; the timeout inventory is in the sidecar `analysis/records/jicofo/jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl-notes.md`, and this record does not re-derive it.

## Behavior notes

1. Three registry indexes: `conferences` (room JID → conference, ConcurrentHashMap), `conferencesCache` (CopyOnWriteArrayList), and `conferencesByMeetingId`; all mutation is guarded by `conferencesSyncRoot`, and the map must stay concurrent because `getConferenceCount` reads `size` without the lock (FocusManager.kt:56-69).
2. `conferenceRequest` is the creation/join entry: under the lock, an existing conference gets `rescheduleConferenceStartTimeout` (repeat request keeps it alive); a new one is created under the lock but `start()` runs outside it, and start exceptions propagate to the caller (FocusManager.kt:88-117).
3. `createConference` builds `JitsiMeetConferenceImpl` with the pinned JVB version and every service handle (XMPP, bridge selector, jibri/SIP detectors, auth authority, itself as `ConferenceListener`), registers it in both indexes, and bumps conference-count/created metrics when `includeInStatistics` (FocusManager.kt:119-151).
4. `conferenceEnded` removes the conference from all three indexes, decrements the metric, notifies the breakout room's main conference asynchronously on the IO pool, then snapshots and calls every `ConferenceStore.Listener` (FocusManager.kt:154-181).
5. `meetingIdSet` enforces meeting-ID uniqueness across all conferences: a duplicate returns false, which makes the conference's join fail (FocusManager.kt:183-194; sidecar section 1, step 3).
6. `updateMetrics` runs on the shared `MetricsUpdater` interval: participant totals, conference-size buckets, sum-of-squares endpoint pairs, largest conference, visitor counts, and active jibri session counts; conferences with zero allocated participants count as size 1 (FocusManager.kt:221-276, 249-251).
7. The `stats` getter merges `ConferenceMetrics`, `JibriStats`, and queue statistics into one JSON tree for the REST surface, flattening child hierarchies deliberately (FocusManager.kt:278-315).
8. Pinning: `pinConference` replaces any prior pin; pins store the JVB version and an expiry truncated to seconds and expire lazily inside `getBridgeVersionForConference`/`getPinnedConferences` under the lock; the pinned version feeds conference creation (FocusManager.kt:327-383, 128, 358-363).
9. `registrationChanged` and `visitorConnectionReset` fan out over `conferencesCache`; the visitor reset catches per-conference exceptions so one bad conference cannot break the loop (FocusManager.kt:385-399).
10. `start()` registers `updateMetrics` with the metrics container's updater (FocusManager.kt:75-77).

## Rust design

One focus-registry actor owns the three indexes as plain `HashMap`/`Vec` state; `conferenceRequest`, `conferenceEnded`, pin CRUD, and fan-outs become typed messages (`Command::CreateOrJoin`, `Command::ConferenceEnded`, ...). The three-way index plus `conferencesSyncRoot` collapses into actor state — no concurrent maps or copy-on-write list, and the unsynchronized-size subtlety (fact 1) disappears. Conference creation spawns a per-conference actor whose handle joins the registry; `meetingIdSet` becomes a registry method answering the conference actor's join step. Pins keep lazy expiry (an `Instant` compare on access). `updateMetrics` is one `tokio::time::interval` task that snapshots the registry in a single pass. Listener fan-out becomes a `tokio::sync::mpsc` per listener or a broadcast channel; the breakout-main-room notification is a message to the main conference's actor. Error semantics preserved: creation failure propagates to the IQ/REST caller; visitor-reset fan-out isolates per-conference failures.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Build the `stats`/`getDebugState` JSON on demand only, and compute `updateMetrics` in one pass over a snapshot | Removes repeated full-registry iteration and per-poll JSON allocation when /stats or /debug is polled during a join storm | low | Checklist items 1 and 3 (docs/10-performance-playbook.md#5): the getter allocates a fresh ObjectNode on every access upstream; a cached-until-dirty snapshot or on-request build keeps polls off the actor's command path |

## Tests and fixtures

Port `jicofo/src/test/kotlin/org/jitsi/jicofo/FocusManagerTest.kt` (create/join dedup, ended cleanup, meeting-ID uniqueness, pin expiry). Fixtures: a captured conference IQ under `fixtures/focus-iq/` to drive `conferenceRequest` end to end.

## Open questions

1. `getConferenceCount` reads `Map.size` without the lock (FocusManager.kt:56-63); nothing in this file calls it — confirm the caller and whether the actor port needs a lock-free count (a message-returning count is fine). resolved: the code itself declares lock-free reads safe: FocusManager.kt:59-62 comment; the actor port returns the count via a message
2. Pin entries have no owner check: any REST caller can pin an arbitrary room (Application.kt:305). Confirm intended authz when the ktor record is written. resolved: the ktor Application record covers the routes (see analysis/records/jicofo/jicofo/src/main/kotlin/org/jitsi/jicofo/Application.md if present, else JicofoServices record); unauthenticated pin is an upstream fact — keep parity and note in review
