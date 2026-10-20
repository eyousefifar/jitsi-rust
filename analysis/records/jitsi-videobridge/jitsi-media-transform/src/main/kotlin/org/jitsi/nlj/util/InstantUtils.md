---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/InstantUtils.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/InstantUtils.kt
lang: kt
loc: 21
kind: source
priority: 0
target: bridge
subsystem: media.observability
status: done
decision: adapt
risk: low
requirements: [R-mx-010]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/PacketIOActivity.kt]]"
---

## Purpose

One helper, `latest(vararg instants: Instant)`, that reduces a list of instants to the maximum (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/InstantUtils.kt:21).

## In the system

The only user is `PacketIOActivity`, which derives "last activity" timestamps from combinations of last RTP receive, last RTP send, and last ICE activity instants (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/PacketIOActivity.kt:51, 57, 63). Those timestamps feed inactivity detection and stats (R-mx-010).

## Behavior notes

1. `latest` uses `reduce { a, b -> maxOf(a, b) }`; it throws on an empty argument list, which follows from `reduce` semantics (InstantUtils.kt:21). `unverified`: no test covers the empty case.
2. It is a vararg function; every call site passes two or three instants (PacketIOActivity.kt:51, 57, 63).

## Rust design

Adapt, do not port as a module. `std::time::Instant` implements `Ord`, so `latest` is `[T]::iter().max()` or `a.max(b)` at the call sites. Write the two-or-three-argument max inline in the `PacketIOActivity` port and note the origin in a comment. Safe change: identical semantics for non-empty inputs; for the empty case, return `Option<Instant>` instead of panicking, which no upstream call site hits (fact 2).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): the function compares two or three `Instant` values on stats-update paths, not per packet. Allocations: none (Rust iterators over stack values). Copies: none. Locks: none. Syscalls: none. At 10x scale: nothing grows. No technique from docs/10 sections 2, 3, or 4 applies; "none applies" because the file is a two-line comparison helper.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | No data path, no state, no I/O |

## Tests and fixtures

No upstream test exists (no `InstantUtilsTest` in `jitsi-media-transform/src/test`, verified by directory listing, 2026-10-20). Coverage transfers to the `PacketIOActivity` port, which is where the behavior is observable. No fixtures.

## Open questions

- none
