---
id: lib-jitsi-meet:webpack-shared-config.js
repo: lib-jitsi-meet
path: webpack-shared-config.js
lang: js
loc: 70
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
  - "[[lib-jitsi-meet:karma.conf.js]]"
---
## Purpose

Shared webpack fragment: babel transpile targets, source maps, size budgets, and resolve rules.

## In the system

Called from `webpack.config.js` with `(minimize, analyzeBundle)`. The babel target list is chrome 80, electron 10, firefox 68, safari 14 (lib-jitsi-meet:webpack-shared-config.js:28-33).

## Behavior notes

1. It ignores `@xmldom/xmldom` and `ws` imports via IgnorePlugin, so the browser bundle never pulls the RN XML DOM or the Node WebSocket shim (lib-jitsi-meet:webpack-shared-config.js:55).
2. Dev builds get inline source maps and a `process` ProvidePlugin; production gets real source maps and module concatenation (lib-jitsi-meet:webpack-shared-config.js:7-9, 42-47, 61-64).
3. The performance budget errors when an asset or entrypoint exceeds 1.25 MiB (lib-jitsi-meet:webpack-shared-config.js:49-53).

## Rust design

Drop. Build tooling. Keep the browser-target fact: the stock client supports browsers down to chrome 80/safari 14, which bounds the JS feature set a Nitro fallback path may use (R-cl-002).

## Performance opportunities

None applies. Build-time only (docs/10-performance-playbook.md#5).

## Tests and fixtures

none.

## Open questions

none.
