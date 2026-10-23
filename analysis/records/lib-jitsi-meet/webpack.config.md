---
id: lib-jitsi-meet:webpack.config.js
repo: lib-jitsi-meet
path: webpack.config.js
lang: js
loc: 37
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
  - "[[lib-jitsi-meet:index.js]]"
  - "[[lib-jitsi-meet:modules/e2ee/Worker.ts]]"
---
## Purpose

Webpack build config. It emits the UMD library bundle `JitsiMeetJS` and the E2EE worker bundle.

## In the system

Entry `./index.js` builds `dist/umd/lib-jitsi-meet(.min).js` as a UMD library named `JitsiMeetJS` (lib-jitsi-meet:webpack.config.js:12-20). A second entry builds `modules/e2ee/Worker.ts` to `dist/umd/lib-jitsi-meet.e2ee-worker.js` without minification (lib-jitsi-meet:webpack.config.js:21-35).

## Behavior notes

1. Production mode defaults when `argv.mode` is undefined; minimize follows production (lib-jitsi-meet:webpack.config.js:6-10).
2. `ANALYZE_BUNDLE` toggles the bundle analyzer through the shared config (lib-jitsi-meet:webpack.config.js:10).

## Rust design

Drop. JS packaging tooling. The Rust client workstream has its own bundling. The one fact worth keeping: the E2EE worker ships as a separate unminified bundle, which the Nitro design must mirror when it moves E2EE crypto natively.

## Performance opportunities

None applies. Build-time only (docs/10-performance-playbook.md#5).

## Tests and fixtures

none.

## Open questions

none.
