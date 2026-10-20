---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Util.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Util.kt
lang: kt
loc: 80
kind: source
priority: 0
target: bridge
subsystem: media.util
status: done
decision: adapt
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ArrayCache.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketStreamStatsNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/NodeStatsBlockExtensions.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9Picture.kt]]"
---

## Purpose

A grab bag of small helpers: an Mbps calculator, iteration shortcuts over untyped iterables, floor-mod, list set-and-extend, a stack-trace stringifier, a JSON object merge, and the `PacketPredicate` alias (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Util.kt:24-80). Each helper has its own consumer set; two helpers are unused.

## In the system

Live consumers: `getMbps` feeds node-stat bitrate formatting (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/NodeStatsBlockExtensions.kt:19, 31); `floorMod` backs ring-buffer indexing in [[jitsi-videobridge:.../util/ArrayCache.kt]] (ArrayCache.kt:82, 226); `appendAll` merges stats JSON in `RtpSenderImpl` and `PacketStreamStatsNode` (RtpSenderImpl.kt:65, 351-355; PacketStreamStatsNode.kt:20, 53); `PacketPredicate` types the demuxer paths in `Node` and `RtpReceiverImpl` (Node.kt:30, 496, 517; RtpReceiverImpl.kt:66, 214-265); `setAndExtend` grows VP9 frame vectors in jvb (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9Picture.kt:21, 45). Dead helpers: `forEachAs` has no call site (only a KDoc mention and a redefined specialization in [[jitsi-videobridge:.../PacketInfo.kt]] at PacketInfo.kt:289-296), and `forEachIf` and `getStackTrace` have no references anywhere in the clone. Verified by grep of the whole clone.

## Behavior notes

1. `getMbps(bytes, duration)` returns `bytes * 8.0 / (millis * 1000)` and maps NaN (zero duration) to -1.0 (Util.kt:26-29).
2. `forEachAs` casts every element to `Expected` and would throw on mismatch; no caller exists (Util.kt:33-41).
3. `forEachIf` acts only on elements that are `Expected`; no caller exists (Util.kt:42-46).
4. `floorMod` is `Math.floorMod` for Int and Long, as an infix (Util.kt:48-50).
5. `setAndExtend(index, element, filler)` writes the element at index, filling any gap between the current size and the index with the filler (Util.kt:52-63).
6. `getStackTrace` renders the current thread's stack, one frame per line (Util.kt:65-72); no caller.
7. `appendAll(other)` copies every field of another JSON object into this one (Util.kt:74-78).
8. `PacketPredicate` is `java.util.function.Predicate<Packet>` (Util.kt:80).

## Rust design

Adapt, not port: the file dissolves into idiomatic Rust at its consumers' modules.

- `getMbps` becomes `fn mbps(bytes: u64, d: Duration) -> f64` with the same -1.0 on zero duration, used by the stats formatter.
- `floorMod` disappears: `i64::rem_euclid` / `usize` wrapping arithmetic in ArrayCache's port.
- `setAndExtend` becomes a small `fn set_and_extend<T: Clone>(v: &mut Vec<T>, idx: usize, el: T, filler: T)` in the VP9 bitrate-control port.
- `appendAll` becomes `serde_json::Map::extend` (or `merge`) in the stats JSON builders.
- `PacketPredicate` becomes `type PacketPredicate = Arc<dyn Fn(&Packet) -> bool + Send + Sync>` or a boxed closure type in the node framework; the demuxer records own the decision.
- Dropped: `forEachAs`, `forEachIf` (facts 2-3: no callers; Rust's type system makes the unchecked cast unnecessary), and `getStackTrace` (fact 6: no callers; `tracing` spans replace stack dumps).

All drops are of dead code, verified by grep, so nothing observable changes.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1)-(4) the helpers add no allocations beyond what callers do; `PacketPredicate` closures are per-node, not per-packet allocations. (5) nothing at scale. (6) none applies.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | helpers only; the owning records carry their own hot-path analysis (docs/10#5 item 6) |

## Tests and fixtures

Written reason for the empty list: no upstream unit test targets this file. Each survivor is asserted through its consumer's tests (`ArrayCacheTest` for rem_euclid indexing, stats tests for `getMbps` and JSON merge). Add a small Rust unit test for `set_and_extend` gap filling when the VP9 control port lands.

## Open questions

- none
