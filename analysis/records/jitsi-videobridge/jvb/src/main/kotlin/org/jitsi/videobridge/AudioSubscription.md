---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AudioSubscription.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/AudioSubscription.kt
lang: kt
loc: 81
kind: source
priority: 1
target: bridge
subsystem: media.audio
status: done
decision: port
risk: medium
requirements: [R-mx-002, R-mx-006]
touchpoints: ["ReceiverAudioSubscription@bridge-channel"]
rust_crates: [rustc_hash]
perf_items: 1
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/AudioSubscriptionTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AudioSubscriptionManager.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/message/BridgeChannelMessage.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayedEndpoint.kt]]"
---
## Purpose

One endpoint's audio subscription state: mode (`all`), explicit include/exclude source-name sets, and the SSRC sets those names currently resolve to. It answers two per-packet questions: is this SSRC wanted, and is it explicitly wanted (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AudioSubscription.kt:24-59).

## In the system

Owned by `AudioSubscriptionManager`, one instance per subscribing endpoint, created lazily in `setEndpointAudioSubscription` (AudioSubscriptionManager.kt:68-79). The subscription message is the bridge-channel `ReceiverAudioSubscription` (`all`/`include`/`exclude`, message/BridgeChannelMessage.kt:521-562; legacy "All"/"None"/"Include"/"Exclude" modes map onto it at 556-562). Source descriptors come from `relay/AudioSourceDesc`. Name-to-SSRC resolution runs against the manager's authoritative known-source set, never the caller's snapshot (AudioSubscriptionManager.kt:76-78).

## Behavior notes

1. State: `all` (default for unnamed sources), `include`/`exclude` name sets, `includedSsrcs`/`excludedSsrcs` resolved SSRC sets, one monitor lock (AudioSubscription.kt:26-34).
2. `updateSubscription` replaces all state atomically under the lock and re-resolves names to SSRCs from the given sources; only sources with a non-null name match (AudioSubscription.kt:36-46).
3. `isSsrcWanted`: exclude wins over include, include wins over the `all` default (AudioSubscription.kt:48-52).
4. `isExplicitlyWanted` is include-only and not satisfied by `all`; this is the gate that keeps synthetic sources (e.g. translation tracks) off endpoints that did not explicitly subscribe (AudioSubscription.kt:54-59).
5. Source additions extend the resolved SSRC sets with matches for the new descs; removals subtract the removed SSRCs from both sets (AudioSubscription.kt:61-70). Name sets never change here, so a later re-added source with the same name is picked up on the next add event.
6. `debugState` emits `all`, `include`, `exclude`, `included_ssrcs`, `excluded_ssrcs` under the lock (AudioSubscription.kt:72-80).

## Rust design

`struct AudioSubscription { all: bool, include: HashSet<Box<str>>, exclude: HashSet<Box<str>>, included_ssrcs: HashSet<u32>, excluded_ssrcs: HashSet<u32> }` with the same five operations. Locking: the port keeps the manager's invariant instead of a per-object lock - the subscription is mutated only under the manager lock or (preferred, R-mx-006) on the conference control task, so the `synchronized` blocks disappear and `is_ssrc_wanted` reads a snapshot the endpoint task refreshes. Semantic parity points to keep: exclude > include > all (fact 3); explicit-wanted excludes `all` (fact 4); name resolution ignores null names (fact 2).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): `isSsrcWanted` runs per audio packet per receiver (Endpoint.kt:1013 reaches it via the manager). 1. Allocations: none per query. 2. Copies: none. 3. Locks: upstream takes the object monitor per `updateSubscription`/source event but NOT per `isSsrcWanted` read (fields are read without the lock, AudioSubscription.kt:48-52 — a JMM visibility hazard by construction, since the fields are plain non-volatile vars; the port must not copy this). 4. Syscalls: none. 5. At 10x: two set lookups per packet per endpoint is fine. 6. S3 applies at the manager level (snapshot read on the packet path).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Read SSRC membership from an immutable snapshot on the packet path (no lock) | Lock-free per-packet decision | low | Checklist item 3: the manager already uses the immutable-snapshot pattern for its own hot-path read (AudioSubscriptionManager.kt:46-59); extend it to this class so per-packet reads never take a lock |

## Tests and fixtures

Port `jvb/src/test/kotlin/org/jitsi/videobridge/AudioSubscriptionTest.kt` (398 loc): None/All/Include/Exclude modes (lines 30-123+), source add/remove behavior, explicit-wanted cases. Pure logic; no wire fixture needed.

## Open questions

1. `isSsrcWanted`/`isExplicitlyWanted` read the SSRC sets without holding `lock` while writers mutate them under it (AudioSubscription.kt:48-59 vs 36-43). In Java this is a data race tolerated by luck (reference swaps make it mostly benign). resolved: the port's snapshot design removes it — recorded for review as a deliberate, behavior-neutral change (reference-swap reads only risk a stale set, never a torn one).
