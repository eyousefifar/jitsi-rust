---
id: lib-jitsi-meet:karma.conf.js
repo: lib-jitsi-meet
path: karma.conf.js
lang: js
loc: 81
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
  - "[[lib-jitsi-meet:webpack-shared-config.js]]"
---
## Purpose

Karma test-runner configuration for the upstream unit suite: Jasmine in headless Chrome, bundled through the shared webpack config (lib-jitsi-meet:karma.conf.js:19-81).

## In the system

Only used by the upstream JS test loop. It selects the spec file globs and stubs Node core modules (`crypto`, `fs`, `path`) for the test bundle (lib-jitsi-meet:karma.conf.js:4-17, 41-47).

## Behavior notes

1. Spec globs are `./modules/**/*.spec.{js,ts}`, `./service/**/*.spec.ts`, and root `*.spec.ts`, plus `core-js` as the first file (lib-jitsi-meet:karma.conf.js:41-47).
2. The webpack resolve fallback stubs `crypto`, `fs`, and `path` to empty modules because the Olm build used by the e2ee tests contains guarded Node requires that webpack 5 tries to resolve (lib-jitsi-meet:karma.conf.js:4-17).

## Rust design

Drop. This is a test-harness configuration for the JS codebase. It has no runtime behavior and no wire surface. The corpus keeps it as evidence of how upstream runs its unit suite, which the reviewer agents use when judging `tests_to_port` claims. The decision reason per docs/11 section 3.1 rule 3: no Rust analog exists, and no client behavior depends on it.

## Performance opportunities

None applies. Build tooling, never executed in production (docs/10-performance-playbook.md#5).

## Tests and fixtures

None to port. The spec globs above tell the test-porting agent which files upstream considers the unit suite.

## Open questions

none
