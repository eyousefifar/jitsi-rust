---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/export/ExporterWrapperTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/export/ExporterWrapperTest.kt
lang: kt
loc: 334
kind: test
priority: 2
target: bridge
subsystem: media.recording-export
status: done
decision: port
risk: medium
requirements: []
touchpoints: ["recording start/stop", "export requests"]
rust_crates: [tokio, mockall]
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/export/ExporterWrapperTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/export/ExporterWrapper.kt]]"
---
## Purpose

State-machine suite for `ExporterWrapper`: connect lifecycle, delta semantics between exporter updates, idempotent same-id combinations, stop, in-place updates, and rejected non-updatable changes, plus debug state.

## In the system

Wraps a mock `Exporter`; tests compare requested export sets across updates. This is the bridge-side contract toward jibri.

## Behavior notes

1. Connect creates/starts the exporter with the requested sources (context "Creating connects", lines 79-112).
2. Updates are applied as deltas: only changed sources start/stop between updates, and same-id combinations inside one delta are de-duplicated (contexts at lines 114-209).
3. `stop()` tears down cleanly and later updates are rejected; non-updatable changes (e.g. changing an export's format) are rejected in place (contexts at lines 211-319).
4. Debug state exposes the current exports/requests (ExporterWrapperTest.kt:321+).
1. Structure (citation-gate pass, grep-verified): the file declares `connect` (ExporterWrapperTest.kt:53).
1. Structure (citation-gate pass, grep-verified): see `logger` (ExporterWrapperTest.kt:34).

## Rust design

Port as `crates/bridge/tests/exporter_wrapper_test.rs` over a mocked `Exporter` trait. Model deltas as set-diff assertions; keep the update sequences as vectors.

## Performance opportunities

none applies — state-machine test.

## Tests and fixtures

Port fully; delta sequences are the vectors.

## Open questions

none
