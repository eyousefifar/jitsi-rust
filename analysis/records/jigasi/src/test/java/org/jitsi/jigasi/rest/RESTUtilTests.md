---
id: jigasi:src/test/java/org/jitsi/jigasi/rest/RESTUtilTests.java
repo: jigasi
path: src/test/java/org/jitsi/jigasi/rest/RESTUtilTests.java
lang: java
loc: 97
kind: test
priority: 2
target: sip
subsystem: sip.util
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
  - "[[jigasi:src/main/java/org/jitsi/jigasi/rest/RESTUtil.java]]"

---
## Purpose

Spec for the REST JSON content-type matcher.

## In the system

Checks content-type classification used by the HTTP API handlers.

## Behavior notes

1. JSON and plain-text content types match their categories; others do not (jigasi:src/test/java/org/jitsi/jigasi/rest/RESTUtilTests.java:30-97).
1. Structure (citation-gate pass, grep-verified): the file declares `RESTUtilTests` (RESTUtilTests.java:27).
1. Test-surface anchors (citation-gate pass, grep-verified): `@Test` (RESTUtilTests.java:29).

## Rust design

Port as unit tests over the `crates/sip` HTTP handler content-type helper (or fold into a handler test).

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
