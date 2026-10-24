---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMap.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMap.kt
lang: kt
loc: 222
kind: source
priority: 1
target: focus
subsystem: control.source-signaling
status: done
decision: port
risk: medium
requirements: [R-fc-004, R-fc-005]
touchpoints: ["jingle:source-add/source-remove (XEP-0339 ssma)", "conference-modify@jitsi:colibri2", "JsonMessage sources (jitsi-meet)"]
rust_crates: [serde_json, quick-xml, dashmap]
perf_items: 2
tests_to_port: ["jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMapTest.kt"]
fixtures_needed: ["source-signaling/"]
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSet.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMap.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Extensions.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriAllocation.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/Offer.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/SourceSignaling.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/SourcesToAddOrRemove.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMapTest.kt]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ParticipantInviteRunnableTest.kt]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/source/SourceSignalingTest.kt]]"
---
## Purpose

`ConferenceSourceMap` holds sources from multiple endpoints, keyed by endpoint ID (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMap.kt:27-43). It is the whole-conference (or per-subset) view that the focus diffs, filters, and serializes: the initial offer, the `JsonMessage` sources blob, and the per-endpoint Colibri2 updates all read from it. Reads are lock-free; mutations take one lock (ConferenceSourceMap.kt:31-57).

## In the system

[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMap.kt]] extends it with validated add and remove. `SourceSignaling` keeps two copies per participant (`signaledSources`, `updatedSources`) and applies `stripByMediaType`/`stripSimulcast` filters on copies (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/SourceSignaling.kt:28-108). `JingleSession.addSource`/`removeSource` serialize whole maps into `source-add`/`source-remove` IQs (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt:288-298, 385-392), and the same file wraps `compactJson()` into a `JsonMessage` extension (JingleSession.kt:408-411). `Extensions.kt` builds one with the bridge's feedback sources under the `jvb` owner (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Extensions.kt:40-58) and `ColibriAllocation` carries one per allocation (see the [[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriAllocation.kt]] record). `Offer` holds one for the initial offer (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/Offer.kt:27).

## Behavior notes

1. The map wraps a `ConcurrentHashMap<String, EndpointSourceSet>` by delegation. Read operations and iteration are lock-free; the only exposed mutations (`add`, `remove`, `map`) synchronize on `syncRoot` (ConferenceSourceMap.kt:31-62, 72-81). Raw `Map.put` stays visible to Java but is unsupported (ConferenceSourceMap.kt:34-35).
2. Constructors accept a map (copied, not reused, except the primary), pairs, an owner with a set, or an owner with Jingle contents which runs `EndpointSourceSet.fromJingle` (ConferenceSourceMap.kt:45-54).
3. `add(other)` unions per owner: `endpointSourceSets[owner] += endpointSourceSet` uses the `EndpointSourceSet` set operators (ConferenceSourceMap.kt:72-81).
4. `remove(other)` differences per owner and drops the owner entry when the result is empty; the upstream TODO notes groups whose sources were removed may linger (ConferenceSourceMap.kt:99-113).
5. `plus`/`minus` are copy-out operators built on `copy()` plus the in-place operations, so they never mutate the receiver (ConferenceSourceMap.kt:69, 115-116).
6. `toJingle` merges every endpoint's sources into one shared content map, passing the owner ID as the SSRC-info owner, so one content list describes the whole conference (ConferenceSourceMap.kt:121-125; EndpointSourceSet.kt:205-225).
7. `createSourcePacketExtensions(mediaType)` and `createSourceGroupPacketExtensions(mediaType)` build flat lists for the initial offer path (ConferenceSourceMap.kt:127-145).
8. `stripSimulcast()` applies the per-set strip in place via `map`, which removes owners whose result is empty (ConferenceSourceMap.kt:150-166).
9. `stripByMediaType(retain)` is a no-op when both audio and video are retained; otherwise it filters sources and groups and drops empty owners (ConferenceSourceMap.kt:171-189).
10. `compactJson()` builds `{owner: <set compactJson>}` under the lock (ConferenceSourceMap.kt:87-96). `toJson()` is debug output (ConferenceSourceMap.kt:192-196).
11. `UnmodifiableConferenceSourceMap` overrides the five mutating operations to throw (ConferenceSourceMap.kt:203-222). The lazy `unmodifiable` view is what `JitsiMeetConferenceImpl` hands out (JitsiMeetConferenceImpl.java:1627).

## Rust design

One owned struct per conference: `struct ConferenceSourceMap { entries: HashMap<String, EndpointSourceSet> }`, guarded by conference-task ownership instead of `syncRoot`. The upstream lock exists because Smack threads, MUC threads, and IQ handlers all touch the map; the Rust focus runs conference state on one task with explicit message passing (docs/07-rust-port-architecture.md#3), so reads and writes serialize naturally and the concurrent map disappears. The `unmodifiable` view becomes `&ConferenceSourceMap` borrowing. Keep the operation semantics exactly: union add, difference remove with empty-owner cleanup, copy-out operators, the media-type strip shortcut, and the empty-set drop inside `map` (facts 3-4, 8-9). `compact_json` port with the same key order risk noted in the set record: upstream iterates the ConcurrentHashMap, so owner order is unspecified; the port uses sorted keys and fixes that order in tests, a safe change because clients treat the JSON as a map.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per update: `add`/`remove` rebuild the affected `EndpointSourceSet` once per owner; `plus`/`minus` deep-copy the whole entry map (ConferenceSourceMap.kt:69, 115-116). Fine at signaling rate, but `SourceSignaling` copies per participant on every change; see item 5.
2. Copies: `copy()` clones the entry map per diff computation. The port computes diffs by borrowing instead of copying.
3. Locks: one monitor per mutation plus the concurrent map's internal stripes (ConferenceSourceMap.kt:42-57). Replaced by single-task ownership.
4. Syscalls: none.
5. At 10x scale (100 endpoints): `toJingle` iterates all owners per serialized update; `compactJson` builds one string per caller. The first thing to break is the copy-per-update pattern in `SourceSignaling` (two full map copies per participant per change).
6. Applied techniques: none from sections 2-4; control plane at human-scale rates.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Borrowing diff API (`fn delta(&self, old: &Self) -> (Self, Self)`) instead of `copy().apply{...}` | Removes a full map clone per add/remove/update | low | Checklist items 1-2: upstream's plus/minus and SourceSignaling copies exist for API convenience, not correctness; docs/10#5 |
| Sorted-key deterministic `compact_json` with one reusable buffer per conference | Stable output for tests and fewer allocations per broadcast | low | Checklist item 5: the same string is sent to every endpoint on each source change |

## Tests and fixtures

Port `jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMapTest.kt`. It covers add/remove union and difference semantics, empty-owner cleanup, stripByMediaType, stripSimulcast, and the unmodifiable view throwing. Reuse the `source-signaling/` fixture: a two-endpoint map, the union and difference results, and the combined compact JSON.

## Open questions

1. Whether any consumer depends on the unspecified iteration order of the underlying concurrent map in `toJingle` output. Resolve by reviewing `Offer` construction and the lib-jitsi-meet parser during the port. Currently unverified. blocked: port-time review of Offer construction + the lib-jitsi-meet parser for iteration-order dependence
