---
id: jicofo:jicofo/src/main/java/org/jitsi/jicofo/version/CurrentVersionImpl.java
repo: jicofo
path: jicofo/src/main/java/org/jitsi/jicofo/version/CurrentVersionImpl.java
lang: java
loc: 101
kind: source
priority: 2
target: focus
subsystem: focus.runtime
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [std]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt]]"
---
## Purpose

Holds the focus's own version, parsed at class-init time from the jar manifest's Implementation-Version in the shape `major.minor-buildId` (jicofo:jicofo/src/main/java/org/jitsi/jicofo/version/CurrentVersionImpl.java:31-101).

## In the system

Static constants consumed in three places: the MUC presence version extension when a room is joined (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:644, 2190), the `/about/version` REST surface (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ktor/Application.kt:126-127), and the `version` entry in the stats JSON (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt:221, 262).

## Behavior notes

1. The static block parses Implementation-Version with regex `(\d*)\.(\d*)-(.*)`; unparsable numbers keep their defaults (CurrentVersionImpl.java:41-65).
2. Defaults without a manifest: major 1, minor 1, build id `build.git` (CurrentVersionImpl.java:37-39, 91-92).
3. `PRE_RELEASE_ID` is a constant null (CurrentVersionImpl.java:86).
4. `VERSION` is a `VersionImpl("JiCoFo", major, minor, buildId, null)` built once (CurrentVersionImpl.java:94-100).

## Rust design

A `Version` const in the focus crate: parse `env!("CARGO_PKG_VERSION")` (or an override option set by the release build) into (major, minor, build) at startup with the same fallback to 1.1/`build.git`. Wire note: the string reaches MUC presence, where room participants and ops tooling see it — keep the `major.minor-build` render shape identical. `toString` formatting lives in `VersionImpl` (jitsi-utils), not this file; confirm the exact format when porting the presence extension.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | Parsed once at startup; never on a message path (docs/10-performance-playbook.md#5). |

## Tests and fixtures

No upstream test. decision: port with this written reason — acceptance is a unit test over the parser: valid `2.1-abc`, malformed, and missing inputs produce the documented constants.

## Open questions

1. The exact `VersionImpl.toString` output format lives in jitsi-utils; confirm it (suspected `major.minor-build`) before wiring presence. blocked: jitsi-utils is not cloned under reference/ (VersionImpl.toString lives there)
