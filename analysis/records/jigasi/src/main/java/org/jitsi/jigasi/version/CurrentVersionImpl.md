---
id: jigasi:src/main/java/org/jitsi/jigasi/version/CurrentVersionImpl.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/version/CurrentVersionImpl.java
lang: java
loc: 94
kind: source
priority: 1
target: sip
subsystem: sip.bootstrap
status: done
decision: adapt
risk: low
requirements: [R-fc-006]
touchpoints: ["ColibriStatsExtension (version stat in brewery and MUC presence)"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/version/VersionActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/version/AbstractVersionActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/stats/Statistics.java]]"
---

## Purpose

`CurrentVersionImpl` holds jigasi's version constants. The values are rewritten by the build system from the jar manifest, so the file and the build must stay in sync (CurrentVersionImpl.java:23-29).

## In the system

`VersionActivator` hands `CurrentVersionImpl.VERSION` to the OSGi `VersionService` (VersionActivator.java:33-36). The stats layer puts it into brewery presence (Statistics.java:882-884) and the MUC join presence carries it as a version stat (JvbConference.java:1006-1007). Clients and the focus read it to recognize gateway versions.

## Behavior notes

1. Defaults are major 1, minor 1, null build id (CurrentVersionImpl.java:36-38).
2. The static block reads the package `ImplementationVersion` and parses it with `(\d*)\.(\d*)-(.*)`; number parse failures keep the defaults, and the whole third group becomes the build id (CurrentVersionImpl.java:40-64).
3. `VERSION_MAJOR` and `VERSION_MINOR` are the parsed values frozen into finals (CurrentVersionImpl.java:69-74).
4. `PRE_RELEASE_ID` is always null (CurrentVersionImpl.java:79).
5. `NIGHTLY_BUILD_ID` is the parsed build id, else the literal `"build.git"` (CurrentVersionImpl.java:84-85).
6. `VERSION` is a `VersionImpl("Jigasi", major, minor, nightlyBuildId, null)` (CurrentVersionImpl.java:87-93).
7. Manifest format is `2.1-build-id` (CurrentVersionImpl.java:32-35). So on the wire a jigasi reports e.g. `Jigasi 2.1.4027.git-abc`.

## Rust design

Replace manifest injection with build-time injection: a `build.rs` (or `env!("CARGO_PKG_VERSION")` plus an optional `JIGASI_BUILD_ID` env) producing the same `major.minor-buildid` string, and the same `"build.git"` fallback (fact 5). Keep the application name `"Jigasi"` exactly; the focus's jigasi detection and clients display it. A `Version` type shared with `AbstractVersionActivator`'s port avoids duplicate parsing.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | Constant data computed once at class load (fact 2); zero runtime cost. |

## Tests and fixtures

No upstream test. Decision `adapt`. Port-level test: parse `"2.1-something-long"`, malformed majors falling back to 1/1, and the `"build.git"` fallback. Fixture: the exact version stat XML in `muc-presence/` should embed a real version string so round-trip stays honest.

## Open questions

none.
