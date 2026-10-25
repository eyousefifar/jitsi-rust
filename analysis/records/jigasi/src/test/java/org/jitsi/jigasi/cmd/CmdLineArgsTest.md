---
id: jigasi:src/test/java/org/jitsi/jigasi/cmd/CmdLineArgsTest.java
repo: jigasi
path: src/test/java/org/jitsi/jigasi/cmd/CmdLineArgsTest.java
lang: java
loc: 85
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
  - "[[jigasi:src/main/java/org/jitsi/jigasi/cmd/CmdLine.java]]"

---
## Purpose

Spec for command-line parsing: JVB args mapping and required-arg validation.

## In the system

Tests `CmdLine` used by Main to build the config.

## Behavior notes

1. `--port`-style args parse into properties (jigasi:src/test/java/org/jitsi/jigasi/cmd/CmdLineArgsTest.java:28-60).
2. A missing required arg fails (jigasi:src/test/java/org/jitsi/jigasi/cmd/CmdLineArgsTest.java:63-85).
1. Structure (citation-gate pass, grep-verified): the file declares `CmdLineArgsTest` (CmdLineArgsTest.java:21).

## Rust design

Port as `clap` arg definitions in `crates/sip` main; keep the same flag names for deployment compatibility.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
