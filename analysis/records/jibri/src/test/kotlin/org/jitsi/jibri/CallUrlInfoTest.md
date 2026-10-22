---
id: jibri:src/test/kotlin/org/jitsi/jibri/CallUrlInfoTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/CallUrlInfoTest.kt
lang: kt
loc: 97
kind: test
priority: 2
target: recorder
subsystem: recorder.tests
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
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/CallUrlInfo.kt]]"
---

## Purpose

Unit tests for `CallUrlInfo`: field assignment, `callUrl` formatting with and without url params, and the equality/hash table. Pure logic; no I/O.

## In the system

Only consumer of the `CallUrlInfo` port. It is the acceptance check named in the source record's `Tests and fixtures` section.

## Behavior notes

1. `callUrl` is `"baseUrl/callName"` without params and `"baseUrl/callName#one&two&three"` with params (jibri:src/test/kotlin/org/jitsi/jibri/CallUrlInfoTest.kt:34-49).
2. Equality table: a duplicate is equal; differing baseUrl or callName is not; case-only differences (`BASEURL`, `CALLNAME`) are equal, and equal instances have equal hash codes (jibri:src/test/kotlin/org/jitsi/jibri/CallUrlInfoTest.kt:64-91).
3. `urlParams` never affect equality: the with-params instance equals the plain one (jibri:src/test/kotlin/org/jitsi/jibri/CallUrlInfoTest.kt:71-81).
4. A `CallUrlInfo` is not equal to `null` or a foreign type (jibri:src/test/kotlin/org/jitsi/jibri/CallUrlInfoTest.kt:51-63).

## Rust design

Port as `crates/recorder::call_url_info::tests`. The table at lines 73-82 becomes a `proptest`-style array or `rstest` case list: `("BASEURL", true)`, `("baseUrl"+"params", true)`, etc. Rust `PartialEq` never equals `null`, so fact 4's null case collapses into the foreign-type case (`info == "string"` is false by construction); keep only the table.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/recorder::call_url_info::tests` (see source record `[[jibri:src/main/kotlin/org/jitsi/jibri/CallUrlInfo.kt]]`). Vectors worth keeping: `"baseUrl/callName#one&two&three"`, the case-insensitivity pair, and the params-ignored pair. No fixtures.

## Open questions

none
