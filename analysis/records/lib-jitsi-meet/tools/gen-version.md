---
id: lib-jitsi-meet:tools/gen-version.js
repo: lib-jitsi-meet
path: tools/gen-version.js
lang: js
loc: 21
kind: source
priority: 2
target: client
subsystem: client.build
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
  - "[[lib-jitsi-meet:webpack.config.js]]"
---
## Purpose

Build script. It writes `version.ts` containing the current git short hash as `COMMIT_HASH`.

## In the system

Invoked by the build before webpack; the generated file is imported for version reporting. `LIB_JITSI_MEET_COMMIT_HASH` overrides the git lookup and a failed lookup yields `'development'` (lib-jitsi-meet:tools/gen-version.js:9-12).

## Behavior notes

1. The commit hash comes from the environment variable or `git rev-parse --short HEAD`, with `development` as fallback (lib-jitsi-meet:tools/gen-version.js:9-12).
2. It writes the file `version.ts` next to the repo root with a single exported const (lib-jitsi-meet:tools/gen-version.js:13-19).

## Rust design

Drop. Build-time codegen with no runtime behavior. A Rust workspace uses its own version plumbing (`env!("GIT_HASH")` or build.rs). No wire or behavior impact.

## Performance opportunities

None applies. Runs once per build (docs/10-performance-playbook.md#5).

## Tests and fixtures

none.

## Open questions

none.
