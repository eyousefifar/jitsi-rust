---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpoint.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpoint.kt
lang: kt
loc: 407
kind: source
priority: 1
target: bridge
subsystem: control.endpoint
status: done
decision: port
risk: medium
requirements: [R-mx-003, R-mx-006, R-mx-010]
touchpoints: ["receiver-video-constraints@jitsi:colibri"]
rust_crates: [tokio, dashmap]
perf_items: 2
tests_to_port: []
fixtures_needed: ["debug/endpoint-debug-state.json"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayedEndpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/ReceiverConstraintsMap.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpointMessageTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpoint.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]]"
---
## Purpose

The endpoint base class: everything shared by a local `Endpoint` and a `RelayedEndpoint` (an endpoint served by a remote bridge). It owns receiver video constraints (who wants this endpoint's sources, at what height), the video-type cache, audio-source indexing, and the expire lifecycle (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpoint.kt:48-58).

## In the system

`Endpoint` and `RelayedEndpoint` extend it; `Conference` constructs both and calls `expire`/`shouldExpire`/`lastIncomingActivity` during shutdown and inactivity sweeps (Conference.java; see the Conference record). The constraint flow: receivers declare interest through `addReceiver` (from `AddReceiverMessage` over the bridge channel, message/BridgeChannelMessage.kt:126, 154; RelayMessageTransport.kt:157-164), the base class recomputes the per-source max height on a dedicated queue, and the subclass `sendVideoConstraints` pushes the result back toward the sender (AbstractEndpoint.kt:262-282, 337). `ReceiverConstraintsMap` (cc/allocation record) holds the per-source receiver sets.

## Behavior notes

1. Identity: (conference, id); the logger carries `epId` context; `statsId` is optional and adds log context when set (AbstractEndpoint.kt:48-64, 90-96).
2. Receiver constraints storage: `ConcurrentHashMap<String, ReceiverConstraintsMap>` keyed by source name; each map is guarded by `synchronized` on itself (AbstractEndpoint.kt:69, 349-360).
3. `addReceiver` inserts or replaces the receiver's constraints and enqueues a recompute only when the value changed (AbstractEndpoint.kt:349-360). `removeReceiver` and `removeSourceReceiver` do the symmetric removal (AbstractEndpoint.kt:374-402). `otherEndpointExpired` removes the expired endpoint as a receiver (AbstractEndpoint.kt:362-365; Endpoint.kt:985 extends it).
4. Constraint recompute runs on a dedicated 128-slot `PacketQueue` to serialize and de-duplicate sends ("we use a queue to prevent races"); the queue handler computes the new max-height `VideoConstraints` and sends only on change (AbstractEndpoint.kt:76-85, 263-282).
5. `maxReceiverVideoConstraints` maps source name to the max over all receivers; the sender must send at least that (AbstractEndpoint.kt:106-111). Only height is constrained today; frame rate is fixed at -1.0 (AbstractEndpoint.kt:277).
6. Video type: `setVideoType` updates the matching `MediaSourceDesc` when present, warns when switching between two enabled types (no re-signal), always updates the cache, and notifies `conference.speechActivity.endpointVideoAvailabilityChanged()` on change (AbstractEndpoint.kt:126-141).
7. The video-type cache exists because video type arrives over the JVB data channel while `MediaSourceDesc`s arrive over colibri2; `applyVideoTypeCache` re-applies cached types to freshly signaled sources (AbstractEndpoint.kt:143-153; setters call it at Endpoint.kt:445, RelayedEndpoint.kt:175).
8. `hasVideoAvailable` checks advertised sources first, then the cache (AbstractEndpoint.kt:117-124).
9. Audio sources: the abstract `audioSources` property plus a volatile SSRC-index rebuilt by `audioSourcesChanged`, so `getAudioSource(ssrc)` is O(1) on the per-packet audio path (Conference.levelChanged) (AbstractEndpoint.kt:296-313).
10. Lifecycle: `expire` sets `isExpired` and calls `conference.endpointExpired(this)` (AbstractEndpoint.kt:210-214). `lastIncomingActivity` defaults to `NEVER` for endpoint types without packet input (AbstractEndpoint.kt:228-229).
11. Abstract surface each subclass implements: `receivesSsrc`, `ssrcs`, `visitor`, `requestKeyframe` (both forms), `isSendingAudio`/`isSendingVideo`, `addPayloadType`, `addRtpExtension`, `setExtmapAllowMixed`, `sendVideoConstraints` (AbstractEndpoint.kt:160-337).
12. `debugState` emits `receiver_video_constraints`, `max_receiver_video_constraints`, `expired`, `stats_id` (AbstractEndpoint.kt:248-257).
13. Events: a `SyncEventEmitter` delivers `sourcesChanged()` to handlers added via `addEventHandler` (AbstractEndpoint.kt:113, 197-203, 404-406).

## Rust design

A trait `Endpoint` in `crates/bridge::endpoint` implemented by `LocalEndpoint` and `RelayedEndpoint` (R-mx-003), sharing one base struct for the state this file owns:

- `receiver_video_constraints: DashMap<String, ReceiverConstraintsMap>` (port of fact 2; keep per-entry locking).
- Constraint recomputes move to the endpoint's own ordered task (R-mx-006): `add_receiver`/`remove_receiver` send a small message on the endpoint mpsc instead of a separate 128-slot queue. One queue per endpoint (not two) preserves fact 4's ordering guarantee - constraint sends stay serialized with the rest of endpoint work.
- `video_type_cache: HashMap<String, VideoType>` and `max_receiver_video_constraints: HashMap<String, VideoConstraints>` live in the base struct guarded by the endpoint task, replacing unsynchronized `mutableMapOf` fields that upstream mutates from multiple threads (fact 7 setters run on transport threads upstream - the port's single-task ownership removes that hazard; keep the fields' observable content identical).
- `audio_sources_by_ssrc` stays a prebuilt index (fact 9); rebuild on set, read lock-free via `ArcSwap` or behind the endpoint task.
- Expiry is a state flag plus a `conference.endpoint_expired` notification; the conference record owns sweep logic.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): 1. Allocations: one `SourceAndHeight` per constraint change, not per packet; zero on packet paths. 2. Copies: `debugState` copies the map for `toString` (fact 12) - debug only. 3. Locks per item: `addReceiver` takes a ConcurrentHashMap bucket plus a synchronized block (fact 2-3); receiver churn is low-rate, but the port moves it onto the endpoint task and removes both. 4. Syscalls: none. 5. At 10x: 100+ endpoints each with a constraint queue is 100+ queue instances and IO_POOL tasks; the port's single-task-per-endpoint model has the same count but no extra queue threads (docs/10#2 S3). 6. S3 applies (channel handoff), S7 partially (fold the constraint queue into the endpoint timer/task).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Fold the dedicated constraints queue into the per-endpoint ordered task | One queue and one wakeup path per endpoint instead of two | low | Checklist item 3 (docs/10#2 S3): upstream runs a second PacketQueue per endpoint just for constraint ordering (fact 4); endpoint-task serialization gives the same ordering |
| Keep the O(1) audio SSRC index (prebuilt map) as upstream | Avoids linear scans of audio sources per audio packet | low | Checklist item 5: `Conference.levelChanged` runs on the audio path per active-speaker change; upstream already rebuilt the index for this reason (fact 9) - port it unchanged |

## Tests and fixtures

No upstream unit test targets this class directly (constraint logic is covered inside conference/Endpoint integration tests; no dedicated AbstractEndpoint test file exists — verified by grep of the test tree). Required: a fixture of an endpoint's `debugState` JSON (`debug/endpoint-debug-state.json`) to pin the debug surface (fact 12), plus ported receiver-constraint behavior tests to be written against the trait (add, change, remove, max recompute, no-op on unchanged value - facts 3-5).

## Open questions

1. `SyncEventEmitter` runs handlers synchronously on the calling thread (fact 13); identify which conference code registers `sourcesChanged` handlers and what thread context they assume. resolved: `Conference` registers the emitter callback that fires `sourcesChanged()` on the endpoint's SyncEventEmitter (AbstractEndpoint.kt:405; see analysis/records/jitsi-videobridge/jvb/src/main/kotlin/org/jitsi/videobridge/Conference.md, corpus complete) — handlers assume the signaling/control-plane thread of whoever mutated sources, which is exactly the hazard the Rust port replaces with endpoint-task messages.
2. Whether `visitor` endpoints ever appear as constraint senders/receivers (visitor routing). blocked: needs the visitors routing records (not yet written into this corpus) — grep of the cc/allocation package shows no visitor-specific branch, so any exclusion happens before allocation; the visitors/relay records must pin it.
