---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/bridgeload/LoadRedistributorTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/bridgeload/LoadRedistributorTest.kt
lang: kt
loc: 140
kind: test
priority: 2
target: focus
subsystem: control.bridge-load
status: done
decision: port
risk: low
requirements: [R-fc-005, R-fc-006]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/bridgeload/LoadRedistributor.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt]]"
---

## Purpose

Kotest spec for the `LoadRedistributor` REST-style operations: `moveEndpoint`, `moveEndpoints`, and `moveFraction`. It pins argument validation, the MoveResult accounting, and largest-conference-first draining.

## In the system

Acceptance check named in the source record's `tests_to_port` (LoadRedistributor.kt record not yet written). Uses mockk `Bridge`/`BridgeSelector`/`JitsiMeetConference` and a real `ListConferenceStore`; each mock conference records the `moveEndpoints` amounts requested of it (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/bridgeload/LoadRedistributorTest.kt:38-55).

## Behavior notes

1. `moveEndpoint` throws `MissingParameterException` on null conference or endpoint id (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/bridgeload/LoadRedistributorTest.kt:65-70).
2. An unparseable conference id throws `InvalidParameterException`; an unknown conference throws `ConferenceNotFoundException`; an unknown bridge throws `BridgeNotFoundException` (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/bridgeload/LoadRedistributorTest.kt:71-81).
3. A successful single move returns `MoveResult(1, 1)`; a refused move (conference returns false) returns `MoveResult(0, 0)` (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/bridgeload/LoadRedistributorTest.kt:82-95).
4. `moveEndpoints` drains the largest conference first: 8 moves hit only the size-10 conference (`MoveResult(8, 1)`); 12 spill into size-5 (`(12, 2)`); 100 is capped by the total 16 (`(16, 3)`) (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/bridgeload/LoadRedistributorTest.kt:98-114).
5. With a conference name given, moves come only from that conference (`(5, 1)`) (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/bridgeload/LoadRedistributorTest.kt:115-121).
6. `moveFraction` scales by total endpoints: 0.5 of 16 -> `(8, 1)`; 1.0 -> `(16, 3)`; null bridge throws `MissingParameterException` (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/bridgeload/LoadRedistributorTest.kt:123-138).
7. Source-side facts pinned by the numbers: conferences sort by descending endpoint count and `MoveResult(moved, conferencesTouched)` sums per call (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/bridgeload/LoadRedistributor.kt:215,238).

## Rust design

Port as `crates/focus::bridgeload::load_redistributor::tests`. Errors become a `MoveError` enum (`Missing`, `Invalid`, `ConferenceNotFound`, `BridgeNotFound`) asserted with `matches!`. The mock store becomes a `Vec<MockConference { name, endpoints, requested_moves }>`; `moveEndpoints` ordering (fact 4) is the key assertion — keep the 10/5/1 size ladder and the 8/12/100/100-with-name probe set.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/focus::bridgeload::load_redistributor::tests`. Vectors worth keeping: the (10, 5, 1) conference ladder; request counts 8, 12, 100; fraction probes 0.5 and 1.0; the MoveResult pairs. No fixtures.

## Open questions

none
