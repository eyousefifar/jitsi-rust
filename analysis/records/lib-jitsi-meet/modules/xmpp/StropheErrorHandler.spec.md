---
id: lib-jitsi-meet:modules/xmpp/StropheErrorHandler.spec.ts
repo: lib-jitsi-meet
path: modules/xmpp/StropheErrorHandler.spec.ts
lang: ts
loc: 391
kind: test
priority: 2
target: client
subsystem: client.xmpp
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["modules/xmpp/StropheErrorHandler.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/xmpp/StropheErrorHandler.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/XmppConnection.ts]]"
---
## Purpose

Tests the centralized Strophe error classifier: extracting code, reason, and message from error elements, timeouts, context merging, and string errors.

## In the system

Karma unit test feeding error elements, null/undefined, and strings into `handleStropheError` (lib-jitsi-meet:modules/xmpp/StropheErrorHandler.spec.ts:11-391).

## Behavior notes

1. An error element inside an IQ yields the numeric code, the condition reason, and the human message; a missing text message still yields code and reason; the raw XML is preserved for debugging (lib-jitsi-meet:modules/xmpp/StropheErrorHandler.spec.ts:19-105).
2. Null and undefined errors classify as timeouts (lib-jitsi-meet:modules/xmpp/StropheErrorHandler.spec.ts:106-133).
3. Context fields merge into the error object, including custom fields (lib-jitsi-meet:modules/xmpp/StropheErrorHandler.spec.ts:134-190).
4. Edge cases: a bare error element not wrapped in an IQ, a missing code attribute, an empty context, and string errors like 'Not connected' all classify without throwing (lib-jitsi-meet:modules/xmpp/StropheErrorHandler.spec.ts:191-391).

## Rust design

Port as an error taxonomy in the client Rust core XMPP module (or `crates/protocol` if the server needs the same classification for conformance). Pure function over parsed XML.

## Performance opportunities

None applies. Per error only (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port the classification table to the client Rust core. No fixtures beyond inline XML.

## Open questions

none.
