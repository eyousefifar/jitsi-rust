---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/SsrcValidationPerfTest.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/SsrcValidationPerfTest.kt
lang: kt
loc: 129
kind: test
priority: 2
target: focus
subsystem: control.source-signaling
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMap.kt]]"

---
## Purpose

Micro-benchmark for `ValidatingConferenceSourceMap` add and remove cost at 500 endpoints.

## In the system

Kotest perf guard next to [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMap.kt]]. It is disabled from CI assertions by design: it only logs timings.

## Behavior notes

1. The map is built with the production limits 20 SSRCs and 20 SSRC groups per user (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/SsrcValidationPerfTest.kt:127-129).
2. One endpoint signals 7 sources (6 video, 1 audio) in one Sim group and three Fid groups (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/SsrcValidationPerfTest.kt:86-102).
3. Single add and single remove of a new endpoint into a 500-endpoint map are measured and must keep the map size consistent (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/SsrcValidationPerfTest.kt:40-51).
4. Sequential add of all 500 endpoints then sequential removal must return the map to size 0 (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/SsrcValidationPerfTest.kt:53-79).

## Rust design

Port as a `criterion` benchmark plus a correctness smoke test in `crates/focus` over the ported `ConferenceSourceMap`. The Rust map must show flat per-add cost at 500 endpoints (HashMap lookups, no O(n) scans).

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. Port into `crates/focus` benches: `single_add`, `single_remove`, `sequential_add_remove`. Fixtures: none; SSRC sets are generated (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/SsrcValidationPerfTest.kt:86-113).

## Open questions

none.
