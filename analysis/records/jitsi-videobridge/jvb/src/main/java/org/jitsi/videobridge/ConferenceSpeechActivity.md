---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/ConferenceSpeechActivity.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/ConferenceSpeechActivity.java
lang: java
loc: 448
kind: source
priority: 1
target: bridge
subsystem: control.speech
status: done
decision: port
risk: medium
requirements: [R-mx-006]
touchpoints: ["DominantSpeakerEndpointChangeEvent", "RTP audio level"]
rust_crates: [tokio, parking_lot]
perf_items: 2
tests_to_port:
  - "jvb/src/test/kotlin/org/jitsi/videobridge/SpeechActivityTest.kt"
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/LoudestConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/RecentSpeakersList.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ConferenceSpeechActivityConfig.kt]]"
---
## Purpose

Tracks who is talking in a conference. It wraps `DominantSpeakerIdentification` (from jitsi-utils), keeps three ordered views of the endpoints — by speech activity, in LastN order, and the recent-speakers list — and notifies the conference when the dominant speaker or the ordering changes.

## In the system

`Conference` creates exactly one instance and is its `Listener` (Conference.java:344, 1989-2005). Inputs: `levelChanged` per audio level (Conference.java:1561), `endpointsChanged` on membership (Conference.java:947-953), `endpointVideoAvailabilityChanged`, and the 3-second `updateLastNEndpoints` timer (Conference.java:345-358). Outputs feed `Endpoint.lastNEndpointsChanged` -> `BitrateController.endpointOrderingChanged` (Endpoint.kt:630) and the `DominantSpeakerMessage` broadcast (Conference.java:626-648). The loudest-only routing gate reads `isAmongLoudest` from here via `Conference.isRankedSpeaker` (Conference.java:1355-1364). The detection engine `DominantSpeakerIdentification` lives in jitsi-utils, not in `reference/`; its timing parameters are set here (ConferenceSpeechActivity.java:124-138).

## Behavior notes

1. State: `endpointsBySpeechActivity` (all endpoints, dominant first; never-speakers trail in unspecified order), `endpointsInLastNOrder` (video-sending endpoints first, each group in speech order), `recentSpeakers` (capped at configured count + 1 for the dominant), `inSilence`, all under one `syncRoot` (ConferenceSpeechActivity.java:73-104).
2. Silence detection: `inSilence` initializes to the config value; a null active speaker means silence began, a non-null one ends it (98, 165-180).
3. `activeSpeakerChanged`: moves the endpoint to index 0 of the speech list (warn and ignore unknown ids), promotes it in `recentSpeakers`, recomputes LastN order, then fires listener callbacks on the IO pool, not the caller thread (151-207).
4. `updateLastNEndpoints`: partitions by `hasVideoAvailable`, video-first, and reports a change only when the new order differs from the old (216-236).
5. `endpointsChanged`: removes departed endpoints, adds new ones at the end, detects dominant-speaker change by comparing index 0 before/after, and fires recentSpeakers/lastN callbacks accordingly (317-371).
6. `levelChanged` delegates to `DominantSpeakerIdentification.levelChanged(endpointId, level)` and returns the `SpeakerRanking` (or null after expire), which `Conference.levelChanged` uses for the loudest-only gate (308-312; Conference.java:1561-1574).
7. `expire` nulls the listener and the DSI engine and clears the lists under the lock (238-251). All listener reads re-fetch the field and return quietly when null (153-157, 354-358).
8. `getOrderedEndpoints` returns the live `endpointsInLastNOrder` reference, an unmodifiable list after the first update (273-276, 230). `getDominantEndpoint` is the head of recent speakers (260-266).
9. Loudest config is pushed into the DSI engine at construction: track `numLoudest` entries only when `routeLoudestOnly` is on, with energy expire time and alpha percent (133-138; LoudestConfig.kt).

## Rust design

- One `SpeechActivity` struct per conference guarded by a `parking_lot::Mutex`, since every mutation is already serialized in upstream (fact 1). Listener callbacks are not invoked under the lock: collect the event under the lock, then `spawn` on the conference's control task, matching the upstream IO-pool hop (fact 3).
- The three views become `Vec<Arc<AbstractEndpoint>>` clones published through the mutex; `get_ordered_endpoints` returns a snapshot `Arc<[..]>` so the packet path never touches the lock (fact 8).
- `DominantSpeakerIdentification` must be ported as its own module with the silence timeout, loudest tracking, energy decay (alpha/expire) semantics kept byte-exact — it is the source of both `DominantSpeakerMessage` and the audio-drop decisions. The jitsi-utils source is not in `reference/`; fetch it before the port (open question 1).
- `RecentSpeakersList` is a small ordered set with `promote`/`removeAllExcept`; its port is specified in its own record ([jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/RecentSpeakersList.kt]) — this file composes it, it does not re-derive it.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Publish `endpointsInLastNOrder` as an `Arc` snapshot; `getOrderedEndpoints` stays lock-free | Removes a lock acquire on every allocation reorder read (per-packet consumers: BitrateController ordering) | low | Checklist 3: the packet path reads the order; the mutation is rare (speaker change, join/leave) (docs/10#2 S3) |
| Fire listener events from one ordered control task instead of a pool thread per event | Preserves callback order during speaker churn; fewer task spawns | low | Checklist 3: upstream already moves work off the caller; an ordered task also removes the event-reordering hazard its threading model creates (ConferenceSpeechActivity.java:200-206) |

None of the section 2 techniques apply otherwise: no I/O, no allocations per packet (the per-audio-packet path is `levelChanged` -> DSI map update), no syscalls.

## Tests and fixtures

Port `SpeechActivityTest.kt` (dominant speaker ordering, LastN reordering on video availability, endpoint add/remove). Pure logic; no wire fixture required. The DSI port needs its own tests from jitsi-utils (open question 1).

## Open questions

1. `DominantSpeakerIdentification` lives in `jitsi-utils` (imported as `org.jitsi.utils.dsi.*`, ConferenceSpeechActivity.java:20), which is not cloned under `reference/`. The port cannot proceed without it. (`RecentSpeakersList` is local to this repo and already has a record, so it is not part of this question.) blocked: jitsi-utils is not under `reference/` — add the clone or vendor `org.jitsi.utils.dsi` before the port can proceed.
2. Whether `endpointVideoAvailabilityChanged` listeners can observe `listener == null` (expire race) as a NullPointerException, as the unguarded read at 382-385 suggests. resolved: yes, the race window is real — the listener field is read outside the sync block and dereferenced on the IO pool (`listener.lastNEndpointsChanged()` inside `TaskPools.IO_POOL.execute`, ConferenceSpeechActivity.java:381-385), so an expire between check and fire throws NPE (caught by the Throwable handler and logged); the Rust port tolerates it (no-op on a cleared listener) and notes the deliberate deviation.
