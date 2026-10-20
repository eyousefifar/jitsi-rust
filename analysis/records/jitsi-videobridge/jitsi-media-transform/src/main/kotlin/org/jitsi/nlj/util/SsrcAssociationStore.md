---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/SsrcAssociationStore.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/SsrcAssociationStore.kt
lang: kt
loc: 81
kind: source
priority: 0
target: bridge
subsystem: media.util
status: done
decision: port
risk: medium
requirements: []
touchpoints: [RTP]
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ReceiveSsrcStore.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/SsrcAssociation.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/SsrcAssociationType.kt]]"
---

## Purpose

Holds the SSRC associations of one endpoint and answers two lookup directions: secondary SSRC to primary, and primary SSRC plus type to secondary. It also runs a handler callback for every association, with register-and-replay semantics (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/SsrcAssociationStore.kt:24-78).

## In the system

`StreamInformationStoreImpl` owns two instances, one for local and one for remote associations (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt:115-116, 210-213). [[jitsi-videobridge:.../util/ReceiveSsrcStore.kt]] registers the only handler, to demote late-signaled secondaries out of the primary sets (ReceiveSsrcStore.kt:56-58, 81-86). [[jitsi-videobridge:.../util/SsrcAssociation.kt]] is the stored value. Readers of the lookups are the `StreamInformationStore` interface methods used by receive and send nodes (StreamInformation.kt:60-61).

## Behavior notes

1. Storage is a `CopyOnWriteArrayList` plus two immutable maps: by primary (a list, because one primary can have several secondaries) and by secondary (single). Both maps are rebuilt from the list on every add (SsrcAssociationStore.kt:25, 32-33, 53-56).
2. `addAssociation` runs under one lock: append, rebuild maps, then invoke every handler with the new association (SsrcAssociationStore.kt:45-51).
3. `getPrimarySsrc(secondary)` is a map lookup (SsrcAssociationStore.kt:58). `getSecondarySsrc(primary, type)` scans the primary's list for the first match of the type (SsrcAssociationStore.kt:60-61).
4. `isPrimarySsrc(ssrc)` is true when the SSRC is not known as a secondary. Upstream documents a window before associations are processed in which a future secondary still answers true (SsrcAssociationStore.kt:63-71).
5. `onAssociation(handler)` registers the handler and immediately replays every existing association to it, under the same lock as adds, so registration is atomic against the replay (SsrcAssociationStore.kt:37-43, 73-78).

## Rust design

One struct per store, owned by the endpoint task; no lock (the upstream lock exists for cross-thread handler registration, which single-task ownership removes). Keep the register-and-replay contract of fact 5, because `ReceiveSsrcStore` depends on it: `fn on_association(&mut self, handler)` stores the callback and calls it for all current entries. Data: `Vec<SsrcAssociation>` plus `HashMap<u32, Vec<usize>>` by primary and `HashMap<u32, usize>` by secondary, updated incrementally instead of rebuilt; lookups keep fact 3 semantics (first match by type). The fact 4 window disappears only if signaling order changes; keep the definition exactly ("not a known secondary") so behavior matches when associations arrive late.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) upstream allocates two whole maps per association add (fact 1); incremental indexes reduce that to zero. (2) no data copies. (3) one lock per add and per handler registration; none per packet. (4) no syscalls. (5) at 10x scale associations arrive per endpoint signaling, so cost stays flat. (6) none of S1-S9 applies; this is bookkeeping, not packet-path work.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Incremental index maps instead of per-add full rebuild | Removes O(n) map allocation per signaling event | low | rebuild-on-add is pure waste when two index updates suffice (docs/10#5 item 1) |

## Tests and fixtures

Written reason for the empty list: no upstream unit test targets this file. Its behavior is covered through consumers: `RetransmissionSenderTest` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/outgoing/RetransmissionSenderTest.kt:66) and the module factories (ReceiverFactory.kt:69, SenderFactory.kt:66). Add a Rust unit test at port time for facts 3, 4, and 5 (lookup directions, late-demotion window, register-and-replay). No fixtures needed.

## Open questions

- none
