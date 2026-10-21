---
id: jigasi:src/main/java/org/jitsi/jigasi/version/AbstractVersionActivator.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/version/AbstractVersionActivator.java
lang: java
loc: 164
kind: source
priority: 1
target: sip
subsystem: sip.bootstrap
status: done
decision: adapt
risk: low
requirements: [R-fc-006]
touchpoints: ["ColibriStatsExtension (version stat in brewery presence)"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/version/CurrentVersionImpl.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/version/VersionActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/stats/Statistics.java]]"
---

## Purpose

`AbstractVersionActivator` is the OSGi entry point for jigasi's `VersionService`. It asks the subclass for the current version and registers a `VersionServiceImpl` on the OSGi bus, including a version-string parser (AbstractVersionActivator.java:26-40).

## In the system

`VersionActivator` is the only subclass; it supplies `CurrentVersionImpl.VERSION` (VersionActivator.java:33-36) and is registered by `Main` (Main.java:324). The registered service and the parser are consumed by the sip-communicator stack, not by jigasi code directly; jigasi's wire-visible version reporting goes through `Statistics` and `JvbConference`, which read `CurrentVersionImpl` directly (Statistics.java:882-884, JvbConference.java:1006-1007).

## Behavior notes

1. `start` builds the `VersionServiceImpl` from `getCurrentVersion()` and registers it under `VersionService` on the OSGi bus, logging name and version (AbstractVersionActivator.java:74-93).
2. `stop` is empty; the framework unregisters the service (AbstractVersionActivator.java:105-107).
3. The version-string pattern is `(\d+)\.(\d+)\.([\d\.]+)` and must match with exactly 3 groups (AbstractVersionActivator.java:53-54, 138).
4. `parseVersionString` keeps the current application name and pre-release id, replacing only major, minor, and the third group (AbstractVersionActivator.java:140-145).
5. The `VersionServiceImpl` wraps one immutable `Version` (AbstractVersionActivator.java:112-120, 158-162).

## Rust design

Keep a `Version` struct and a `parse_version_string` function in `crates/sip` (or `shared`). The OSGi registration disappears; a `static OnceLock<Version>` replaces the service registry. Keep the parse pattern and the name/pre-release carry-over (fact 4) so version strings round-trip the same. Wire compatibility matters: focus and clients compare jigasi versions from the brewery presence stat and the MUC join presence (Statistics.java:882-884, JvbConference.java:1006-1007).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | Startup-only code (fact 1); nothing runs per message, per packet, or per call. |

## Tests and fixtures

No upstream test targets this class. Decision `adapt`: the OSGi shell is dropped. Port-level test: parse `"2.1.4027"` and dotted third groups like `"1.1.1.2"`, plus the non-matching cases that return null (fact 3).

## Open questions

none.
