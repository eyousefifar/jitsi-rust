---
id: jibri:src/test/kotlin/org/jitsi/jibri/service/AppDataTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/service/AppDataTest.kt
lang: kt
loc: 90
kind: test
priority: 2
target: recorder
subsystem: recorder.service
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [serde_json]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/JibriService.kt]]"
---

## Purpose

Pins JSON deserialization of the `AppData` structure that clients pass in start requests. It proves that `file_recording_metadata.upload_credentials` survives parsing as a plain map, and that unknown top-level fields are ignored.

## In the system

The `AppData` type lives in [[jibri:src/main/kotlin/org/jitsi/jibri/service/JibriService.kt]] (declared there at line 36); this spec is its only direct test (the worklist gives it `test_of: null`). Deserialization uses Jackson's Kotlin mapper (jibri:src/test/kotlin/org/jitsi/jibri/service/AppDataTest.kt:45-46).

## Behavior notes

1. A JSON object with `file_recording_metadata.upload_credentials = {service_name, token}` parses, and the credentials round-trip as an exact map (jibri:src/test/kotlin/org/jitsi/jibri/service/AppDataTest.kt:32-58).
2. An extra unknown top-level field (`other_new_field`) does not break parsing and is dropped (jibri:src/test/kotlin/org/jitsi/jibri/service/AppDataTest.kt:60-88).

## Rust design

Port into `crates/recorder::service` tests. Model `AppData` as `#[serde(rename_all = "snake_case")] file_recording_metadata: Option<serde_json::Map<String, Value>>`; serde ignores unknown fields by default, which matches fact 2 for free. Keep both JSON literals at :33-44 and :61-73 verbatim as Rust string constants — they are the wire-format vectors.

## Performance opportunities

None applies. One-shot deserialization of a small object per start request.

## Tests and fixtures

decision: port. This record is the test; port both cases into the `crates/recorder::service` test module. The two JSON literals double as fixtures; no external files needed.

## Open questions

none.
