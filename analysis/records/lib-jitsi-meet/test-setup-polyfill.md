---
id: lib-jitsi-meet:test-setup-polyfill.ts
repo: lib-jitsi-meet
path: test-setup-polyfill.ts
lang: ts
loc: 68
kind: source
priority: 2
target: client
subsystem: client.testing
status: done
decision: adapt
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:karma-polyfill.conf.js]]"
  - "[[lib-jitsi-meet:modules/util/XMLUtils.ts]]"
---
## Purpose

Karma setup file that makes the browser DOM behave like the React Native xmldom DOM before any spec runs.

## In the system

Loaded by `karma-polyfill.conf.js` before all specs (lib-jitsi-meet:test-setup-polyfill.ts:13). It deletes the element-traversal accessors that xmldom 0.8 does not implement and swaps in the `@jitsi/js-utils` querySelector polyfills.

## Behavior notes

1. It removes `childElementCount`, `firstElementChild`, `lastElementChild`, `nextElementSibling`, and `previousElementSibling` from `Element`, `Document`, and `DocumentFragment` prototypes (lib-jitsi-meet:test-setup-polyfill.ts:22-36).
2. It replaces `querySelector`/`querySelectorAll` on `Element.prototype` and `Document.prototype` with the polyfill implementations the mobile app installs (lib-jitsi-meet:test-setup-polyfill.ts:41-63).
3. `firstChild`, `lastChild`, and `childNodes` stay untouched because xmldom provides them (lib-jitsi-meet:test-setup-polyfill.ts:10-11).

## Rust design

No port. Test-harness only. It documents the DOM feature set the RN client guarantees; any Rust-side XML model in the client workstream must not rely on element-traversal accessors either.

## Performance opportunities

None applies. Setup code, runs once per test page (docs/10-performance-playbook.md#5).

## Tests and fixtures

Not a test itself. It enables the dual-config (browser vs RN-DOM) run of the whole spec suite.

## Open questions

none.
