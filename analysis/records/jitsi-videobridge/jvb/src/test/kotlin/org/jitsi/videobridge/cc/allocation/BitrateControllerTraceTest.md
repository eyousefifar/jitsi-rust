---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerTraceTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerTraceTest.kt
lang: kt
loc: 138
kind: test
priority: 2
target: bridge
subsystem: media.bandwidth-allocation
status: done
decision: port
risk: medium
requirements: []
touchpoints: ["allocation-changed", "debug-state"]
rust_crates: [serde_json]
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerTraceTest.kt"]
fixtures_needed: ["traces/bitrate-controller/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt]]"
---
## Purpose

Replay test: feeds a recorded allocation trace (timestamped events) into a `BitrateController` and counts allocation changes to detect unintended re-allocation churn.

## In the system

Parses trace lines (`parseTs`, `ParsedLine`) from a resource file and drives a real controller with a mock listener. Sits between BitrateControllerTest (synthetic) and PerfTest (timing).

## Behavior notes

1. The number of allocation changes over the trace must stay within the expected count asserted in the "Number of allocation changes" context (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerTraceTest.kt:55-80).
2. Trace lines carry timestamps parsed by `parseTs` into `ParsedLine` events which are applied in order (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerTraceTest.kt:95-102).
3. Endpoint bookkeeping is via the local `Endpoint` data holder at lines 82-93, not real endpoints.
1. Structure (citation-gate pass, grep-verified): the file declares `BitrateControllerTraceTest` (BitrateControllerTraceTest.kt:37).

## Rust design

Port as `crates/bridge/tests/bitrate_controller_trace_test.rs` with the trace file committed under `analysis/fixtures/traces/bitrate-controller/`. Port `parse_ts` verbatim; assert the change count.

## Performance opportunities

none applies — regression-count test, though it doubles as an allocation-churn detector.

## Tests and fixtures

Needs the upstream trace resource located and exported to fixtures before the port can pass (locate via classpath resource in the test at lines 40-55).

## Open questions

Which resource file the trace is loaded from (unverified — resolve from the test's classpath resource name at port time).
