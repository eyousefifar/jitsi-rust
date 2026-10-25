---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AudioSubscriptionManager.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/AudioSubscriptionManager.kt
lang: kt
loc: 208
kind: source
priority: 1
target: bridge
subsystem: media.audio
status: done
decision: port
risk: medium
requirements: [R-mx-002, R-mx-006]
touchpoints: ["ReceiverAudioSubscription@bridge-channel"]
rust_crates: [rustc_hash, arc-swap, serde_json]
perf_items: 2
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/AudioSubscriptionManagerTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AudioSubscription.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AudioSubscriptionManager.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/message/BridgeChannelMessage.kt]]"
---
## Purpose

Conference-wide audio subscription state: per-endpoint `AudioSubscription`s, the authoritative set of known audio sources, and the name-to-subscriber index for local sources. Its hot-path job is one question: is this SSRC's audio wanted by this endpoint (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AudioSubscriptionManager.kt:25-61, 101-115).

## In the system

`Conference` owns one instance (Conference.java:223) and forwards to it: endpoint expiry (`removeEndpoint` + `removeSources` of the endpoint's audio sources, Conference.java:1168-1169), source add/remove events (Conference.java:1293, 1299), subscription messages (`setEndpointAudioSubscription`, Conference.java:1318), the per-packet gate `isEndpointAudioWanted` (Conference.java:1327-1329), the synthetic check used for routing decisions (Conference.java:1261), the explicit-subscription check at keyframe/path decisions (Conference.java:1569), and the debug state (Conference.java:1650). `Endpoint` calls `conference.isEndpointAudioWanted(id, packet.ssrc)` per audio packet (Endpoint.kt:1013). Subscriptions arrive as bridge-channel `ReceiverAudioSubscription` messages.

## Behavior notes

1. State: `audioSubscriptions` (endpoint id to subscription, concurrent map), `subscribedLocalAudioSources` (local source name to subscriber endpoint ids), `knownSources` (authoritative audio source set, guarded by `lock`), and the volatile `ssrcSynthetic` immutable snapshot (SSRC to synthetic flag) (AudioSubscriptionManager.kt:29-59).
2. The upstream comment documents the design: subscriptions resolve against `knownSources` under the same lock that maintains it, closing the race where a subscription concurrent with colibri signaling would resolve against a stale snapshot and permanently drop the source (AudioSubscriptionManager.kt:37-43, 76-78).
3. The packet-path read is a single volatile map read: an SSRC absent from `ssrcSynthetic` is not a currently-known source and is never routed; this closes the synthetic-source leak in both directions (media before/after signaling) (AudioSubscriptionManager.kt:46-59, 101-107).
4. `isEndpointAudioWanted` logic: unknown SSRC drops; synthetic SSRC forwards only on explicit include (`isExplicitlyWanted`); regular SSRC forwards per the endpoint's `isSsrcWanted`; no subscription means true (regular audio is wanted by default) (AudioSubscriptionManager.kt:101-115).
5. `setEndpointAudioSubscription` first rebuilds the endpoint's entries in `subscribedLocalAudioSources` (only `include` counts), then resolves the subscription against `knownSources` (AudioSubscriptionManager.kt:68-79, 129-141).
6. `onSourcesAdded` adds to `knownSources`, rebuilds the classification snapshot, and extends every subscription's resolved SSRC sets (AudioSubscriptionManager.kt:147-153). `removeSources` mirrors it and also drops removed source names from `subscribedLocalAudioSources` (AudioSubscriptionManager.kt:174-181).
7. `removeEndpoint` clears the endpoint from subscriber sets and removes its subscription (AudioSubscriptionManager.kt:164-172).
8. `findSyntheticSource` resolves a synthetic source by name under the lock, so injectors (translation) see the same view as routing (AudioSubscriptionManager.kt:91-99).
9. `debugState` emits `known_sources`, `subscribed_local_sources`, and per-endpoint subscription states under the lock (AudioSubscriptionManager.kt:183-207).
10. Subscription semantics come from the message: `all` default, `include` additive (the only way to receive synthetic sources), `exclude` wins (message/BridgeChannelMessage.kt:521-562).

## Rust design

One `AudioSubscriptionManager` per conference in `crates/bridge::conference`:

- `known_sources: HashSet<AudioSourceDesc>` and the subscription map mutate only on the conference control task (R-mx-006). The volatile snapshot becomes `ArcSwap<HashMap<u32, bool>>` (`ssrc_synthetic`) so the per-packet read stays lock-free and allocation-free (facts 3-4). Per-packet callers (`Endpoint` audio gate) read the `Arc` once.
- Keep the manager's single-lock invariant for subscription resolution (fact 2): in the port, "the lock" is "the control task"; subscription messages queue onto it, so resolution is ordered with source signaling exactly as upstream's `lock` orders it.
- `subscribed_local_audio_sources: HashMap<Box<str>, HashSet<Box<str>>>` rebuilt on subscription change (fact 5).
- Debug state serialized with `serde_json` to the same three keys (fact 9).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): 1. Allocations per packet: zero (one map lookup upstream, one `Arc` clone-free read in the port). 2. Copies: none per packet; snapshot rebuild copies once per source change. 3. Locks per packet: upstream takes none on the hot path (volatile read, fact 3) but takes `lock` per source event and per subscription; the port keeps that on the control task. 4. Syscalls: none. 5. At 10x: snapshot rebuild is O(known sources) per change; fine. 6. S3 applies (immutable snapshot handoff), already upstream's own technique.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep the immutable-snapshot hot-path read as an `ArcSwap` (port of fact 3) | Lock-free, tear-free per-packet gate; also fixes the unlocked `AudioSubscription` reads | low | Checklist item 3: one volatile map read is already the upstream design (AudioSubscriptionManager.kt:46-59); make it explicit in Rust |
| Replace `ConcurrentHashMap` bookkeeping with control-task ownership | Removes concurrent-map overhead per source event; one ordering domain | low | Checklist item 3/6 (docs/10#2 S3): all mutators already serialize on `lock` upstream; the map's own concurrency is unused |

## Tests and fixtures

Port `jvb/src/test/kotlin/org/jitsi/videobridge/AudioSubscriptionManagerTest.kt` (646 loc): None/All/Include/Exclude mode matrix, concurrent-signaling race cases, synthetic-source gating in both leak directions, source add/remove, endpoint removal. Pure logic; no wire fixture. risk: medium - the synthetic-source leak comments (facts 2-3) encode two regression tests; keep them.

## Open questions

1. Which callers consume `isExplicitlySubscribed` (Conference.java:1569). resolved: the single caller is the audio energy-routing gate — Conference.java:1562-1570 returns false (toss the packet) when the source is explicitly Include-subscribed by another endpoint, so `isExplicitlySubscribed` runs on the audio packet path and must be readable as a snapshot without blocking; see analysis/records/jitsi-videobridge/jvb/src/main/kotlin/org/jitsi/videobridge/Conference.md (corpus complete).
