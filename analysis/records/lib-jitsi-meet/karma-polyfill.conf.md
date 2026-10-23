---
id: lib-jitsi-meet:karma-polyfill.conf.js
repo: lib-jitsi-meet
path: karma-polyfill.conf.js
lang: js
loc: 48
kind: source
priority: 2
target: client
subsystem: client.build
status: done
decision: drop
risk: low
requirements: [R-cl-002]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:karma.conf.js]]"
  - "[[lib-jitsi-meet:test-setup-polyfill.ts]]"
---
## Purpose

Second Karma configuration that simulates the React Native environment: it injects the `@jitsi/js-utils` querySelector/querySelectorAll polyfill before all tests (lib-jitsi-meet:karma-polyfill.conf.js:1-7).

## In the system

Extends `karma.conf.js` by prepending `test-setup-polyfill.ts` to the file list and renaming the browser launcher (lib-jitsi-meet:karma-polyfill.conf.js:9-47).

## Behavior notes

1. The polyfill setup file loads before every spec file, so specs run with the same DOM-query surface React Native has (lib-jitsi-meet:karma-polyfill.conf.js:16-23).
2. Its existence documents R-cl-002 practice upstream: library code must work without native DOM query support, and CI enforces it with a dedicated browser run (lib-jitsi-meet:karma-polyfill.conf.js:42-47).

## Rust design

Drop. Test-harness configuration with no runtime behavior and no wire surface. Kept as evidence that upstream already tests a degraded-DOM environment, which supports the JS-fallback requirement for Nitro modules (R-cl-002). Decision reason per docs/11 section 3.1 rule 3.

## Performance opportunities

None applies. Build tooling, never executed in production (docs/10-performance-playbook.md#5).

## Tests and fixtures

None to port. Useful to the Nitro workstream as the model for a "no native layer" CI variant.

## Open questions

none
