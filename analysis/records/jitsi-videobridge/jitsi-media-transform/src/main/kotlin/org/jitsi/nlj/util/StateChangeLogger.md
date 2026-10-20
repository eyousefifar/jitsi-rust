---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StateChangeLogger.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StateChangeLogger.kt
lang: kt
loc: 42
kind: source
priority: 0
target: bridge
subsystem: media.util
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Parser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Parser.kt]]"
---

## Purpose

Logs a boolean stream condition only when it changes: once when it first becomes false, and again when it flips back to true. It exists so per-packet parser checks do not spam the log (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StateChangeLogger.kt:22-41).

## In the system

The VP8 and VP9 parsers hold one logger per tracked header defect and call `setState` per packet: `Vp8Parser` tracks missing picture id, missing extended picture id, and TID without TL0PICIDX (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Parser.kt:39-41); `Vp9Parser` tracks the two picture-id defects (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Parser.kt:41-42). No other consumer exists. Verified by grep of the whole clone.

## Behavior notes

1. State is a nullable `Boolean`; null means never set (StateChangeLogger.kt:30).
2. `setState(newState, instance, instanceDesc)` logs only when the value changes (StateChangeLogger.kt:32-33).
3. On a transition to false it logs "Packet <instance> has <desc>. <instanceDesc>" (StateChangeLogger.kt:34-35).
4. On false-to-true it logs "Packet <instance> source no longer has <desc>. <instanceDesc>". A first observation of true (null to true) logs nothing (StateChangeLogger.kt:36-38).
5. Both messages build their strings lazily; the `cinfo` lambda runs only when the log level is enabled (StateChangeLogger.kt:35-37).

## Rust design

`struct StateChangeLogger { desc: &'static str, state: Option<bool> }` with `fn set_state(&mut self, new: bool, instance: &dyn Display, instance_desc: impl FnOnce() -> String)`. Use `tracing::info!` with lazy field closures to keep fact 5's laziness. Message text stays identical so log-scraping tooling sees the same strings. Owned inline by the parser structs; no locks, no async.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) zero when the state is unchanged: one comparison per packet, no allocation. (2) no copies. (3) no locks. (4) no syscalls. (5) at 10x scale, only the changing packets log. (6) none of S1-S9 applies directly; the laziness of fact 5 is the only performance-relevant property.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep message construction behind the tracing level check (lazy closures) | Zero formatting cost on the steady-state packet path | low | per-packet call sites must not format strings when nothing changed (docs/10#5 item 1) |

## Tests and fixtures

Written reason for the empty list: no upstream unit test targets this file. Its log lines are asserted nowhere upstream. Add a Rust unit test at port time covering facts 2-4 transitions. No fixtures needed.

## Open questions

- The exact log level of `cinfo` (INFO with a lambda) maps to `tracing::info!`; whether the deployment wants these demoted is an operator choice. unverified.
