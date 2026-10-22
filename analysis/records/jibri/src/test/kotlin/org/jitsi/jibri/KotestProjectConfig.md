---
id: jibri:src/test/kotlin/org/jitsi/jibri/KotestProjectConfig.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/KotestProjectConfig.kt
lang: kt
loc: 37
kind: test
priority: 2
target: recorder
subsystem: recorder.tests
status: done
decision: drop
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/Main.kt]]"
---

## Purpose

Kotest project configuration for the upstream test run. It registers one reporter; it contains no tests.

## In the system

Loaded automatically by the kotest runner for every upstream test spec. Nothing in the product depends on it.

## Behavior notes

1. Registers `JunitXmlReporter(includeContainers = false, useTestPathAsName = true, outputDir = "full-test-name-test-results")` so JUnit XML uses the full kotest scope path as the test name (jibri:src/test/kotlin/org/jitsi/jibri/KotestProjectConfig.kt:23-36).

## Rust design

`decision: drop`. This is CI-reporter configuration for the kotest runner, not behavior. `cargo nextest` (or `cargo test -- --format junit` via `libtest-mimic`) provides JUnit output natively; no Rust artifact corresponds to this file. Nothing from it is worth porting.

## Performance opportunities

none applies — test-runner configuration, no code on any path.

## Tests and fixtures

Nothing to port: no assertions exist here. The ported tests themselves keep their names so JUnit output stays greppable, which is this file's only purpose.

## Open questions

none
