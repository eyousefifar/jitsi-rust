---
id: lib-jitsi-meet:modules/browser/index.js
repo: lib-jitsi-meet
path: modules/browser/index.js
lang: js
loc: 3
kind: source
priority: 2
target: client
subsystem: client.media
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/browser/BrowserCapabilities.ts]]"
---
## Purpose

Exports the single `BrowserCapabilities` singleton (lib-jitsi-meet:modules/browser/index.js:1-3).

## In the system

Every `import browser from '../browser'` in the library gets this one instance; detection runs once per JS context.

## Behavior notes

1. The singleton is created at module load, so user-agent parsing happens on first import of any browser-dependent module (lib-jitsi-meet:modules/browser/index.js:3).

## Rust design

No port. One-line re-export; the behavior lives in `BrowserCapabilities`.

## Performance opportunities

None applies. One object construction at load (docs/10-performance-playbook.md#5).

## Tests and fixtures

None. No new fixtures required.

## Open questions

none
