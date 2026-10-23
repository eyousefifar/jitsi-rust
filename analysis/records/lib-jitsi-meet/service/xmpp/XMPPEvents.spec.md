---
id: lib-jitsi-meet:service/xmpp/XMPPEvents.spec.ts
repo: lib-jitsi-meet
path: service/xmpp/XMPPEvents.spec.ts
lang: ts
loc: 119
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
tests_to_port: ["service/xmpp/XMPPEvents.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:service/xmpp/XMPPEvents.ts]]"
---
## Purpose

Regression guard for the public string constants of `XMPPEvents`. The test is brittle on purpose. Any rename, value change, or extra export fails the test until a human updates it.

## In the system

Karma unit test. It imports every export of `service/xmpp/XMPPEvents.ts` and pins each value against its exact string.

## Behavior notes

1. Pins the main XMPP event strings, for example `CALL_INCOMING = 'xmpp.callincoming.jingle'`, `SESSION_ACCEPT = 'xmpp.session_accept'` (lib-jitsi-meet:service/xmpp/XMPPEvents.spec.ts:84), `MESSAGE_RECEIVED = 'xmpp.message_received'`, `MUC_JOINED = 'xmpp.muc_joined'`, `SOURCE_ADD = 'xmpp.source_add'` (lib-jitsi-meet:service/xmpp/XMPPEvents.spec.ts:87), `BRIDGE_DOWN = 'xmpp.bridge_down'` (lib-jitsi-meet:service/xmpp/XMPPEvents.spec.ts:14-119).
2. One pinned value breaks the `xmpp.` prefix convention: `MUC_DENIED_ACCESS = 'xmpp.muc_denied access'` with a space inside the value (lib-jitsi-meet:service/xmpp/XMPPEvents.spec.ts:59).
3. The unknown-members test closes the export set (lib-jitsi-meet:service/xmpp/XMPPEvents.spec.ts, final block).

## Rust design

No Rust code. Port the assertion set as a `(member, exact string)` fixture table; the Rust client workstream consumes it as a conformance check (docs/05, R-cl-001).

## Performance opportunities

None applies. Compile-time string equality checks, no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port as `crates/protocol unit tests (constant registry with exact strings)`. Fixture: `analysis/fixtures/client-constants/` holding the pinned strings.

## Open questions

none.
