---
id: jigasi:src/main/java/org/jitsi/jigasi/version/VersionActivator.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/version/VersionActivator.java
lang: java
loc: 37
kind: source
priority: 1
target: sip
subsystem: sip.bootstrap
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
  - "[[jigasi:src/main/java/org/jitsi/jigasi/version/AbstractVersionActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/version/CurrentVersionImpl.java]]"
---

## Purpose

`VersionActivator` binds jigasi's concrete version to the OSGi `VersionService`: it extends `AbstractVersionActivator` and returns `CurrentVersionImpl.VERSION` (VersionActivator.java:21-36).

## In the system

`Main` starts it as an OSGi bundle activator (Main.java:324). It has no state and no other callers; everything else reads `CurrentVersionImpl` directly.

## Behavior notes

1. The only behavior is returning `CurrentVersionImpl.VERSION` from the `getCurrentVersion` hook (VersionActivator.java:33-36).

## Rust design

Decision `drop`. The class exists only to plug a constant into the OSGi service registry (fact 1). In Rust the version is a build-time constant in the same crate as the version logic; there is no registry to bind into and therefore nothing left to port. The wire-visible behavior (version in presence stats) lives in the `CurrentVersionImpl` and `Statistics` records, which keep this drop safe.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | No code runs after startup binding (fact 1). |

## Tests and fixtures

No upstream test exists and none is needed: the class has one accessor (fact 1). Coverage of version reporting is owned by the `CurrentVersionImpl` port-level tests.

## Open questions

none.
