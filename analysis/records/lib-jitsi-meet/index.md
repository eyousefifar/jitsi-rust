---
id: lib-jitsi-meet:index.js
repo: lib-jitsi-meet
path: index.js
lang: js
loc: 31
kind: source
priority: 2
target: client
subsystem: client.core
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
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
---
## Purpose

The package entry point. It exports the `JitsiMeetJS` module and merges any pre-existing `window.JitsiMeetJS` global namespace into it (lib-jitsi-meet:index.js:1, 31).

## In the system

Webpack's script-tag output overwrites `window.JitsiMeetJS`. This file spreads the existing namespace first and the module second, so pre-assigned globals survive (lib-jitsi-meet:index.js:3-29). Module consumers that import the package directly get the module either way.

## Behavior notes

1. The merge order is `{...window.JitsiMeetJS, ...module}`: module values win over pre-existing global values on key collision (lib-jitsi-meet:index.js:23-29).
2. The merge only runs in a `window` environment; in Node or non-browser contexts it returns the module unchanged (lib-jitsi-meet:index.js:24-28).

## Rust design

No port. Build-glue behavior reference. It documents that the global `JitsiMeetJS` namespace is additive across Jitsi-family projects; any Rust-side JS bundling work for the Nitro fallback path must keep this merge semantics.

## Performance opportunities

None applies. One object spread at library load time (docs/10-performance-playbook.md#5 items 1-6 are all trivially zero).

## Tests and fixtures

No upstream test targets this file. No new fixtures required.

## Open questions

none
