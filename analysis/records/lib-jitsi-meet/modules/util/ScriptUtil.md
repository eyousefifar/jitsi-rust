---
id: lib-jitsi-meet:modules/util/ScriptUtil.ts
repo: lib-jitsi-meet
path: modules/util/ScriptUtil.ts
lang: ts
loc: 84
kind: source
priority: 2
target: client
subsystem: client.util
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

`ScriptUtil` loads external scripts by injecting `<script>` tags and resolves the library's own base URL from the currently executing script (lib-jitsi-meet:modules/util/ScriptUtil.ts:18-84).

## In the system

Exposed as `JitsiMeetJS.util.ScriptUtil` (lib-jitsi-meet:JitsiMeetJS.ts:659).

## Behavior notes

1. `loadScript` uses `currentExecutingScript` to derive `baseScriptSrc` as a fallback for relative URLs (lib-jitsi-meet:modules/util/ScriptUtil.ts:52-56).
2. Options control async/defer and preload behavior on the injected tag (lib-jitsi-meet:modules/util/ScriptUtil.ts:5-16).

## Rust design

No port. Browser-DOM-only helper; no Rust analog is needed for the server stack.

## Performance opportunities

None applies. One-time script loading (docs/10-performance-playbook.md#5).

## Tests and fixtures

None. No new fixtures required.

## Open questions

none
