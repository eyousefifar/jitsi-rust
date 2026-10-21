---
id: lib-jitsi-meet:modules/xmpp/ConnectionPlugin.ts
repo: lib-jitsi-meet
path: modules/xmpp/ConnectionPlugin.ts
lang: ts
loc: 42
kind: source
priority: 0
target: client
subsystem: client.xmpp.core
status: done
decision: adapt
risk: low
requirements: [R-cl-001]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/xmpp/XmppConnection.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.emuc.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.jingle.js]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.ping.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.rayo.ts]]"
---

## Purpose

Tiny factory base class for strophe connection plugins (modules/xmpp/ConnectionPlugin.ts:10-32). It supplies one field, `connection`, and one method, `init(connection)`, which stores the live `XmppConnection`. A second export mixes in `Listenable` so a plugin can also emit events (ConnectionPlugin.ts:37-42). No protocol behavior lives here.

## In the system

Every XMPP protocol module extends one of the two exports and receives the connection through `init` during connect: the MUC plugin `strophe.emuc.ts` (lib-jitsi-meet:modules/xmpp/strophe.emuc.ts:44-62), the Jingle plugin `strophe.jingle.js` (lib-jitsi-meet:modules/xmpp/strophe.jingle.js:119-120), `strophe.ping.ts:86`, `strophe.rayo.ts:24`, and `strophe.logger.ts`. `XmppConnection` calls each plugin's `init` when the underlying strophe connection is created (lib-jitsi-meet:modules/xmpp/XmppConnection.ts, unverified exact line — construction order not read for this record).

## Behavior notes

1. `connection` starts as `null` and is set only by `init` (ConnectionPlugin.ts:19-30). Any plugin method that touches `this.connection` before `init` throws or misbehaves; callers rely on connect ordering.
2. `getConnectionPluginDefinition` takes an optional base class and returns a new anonymous subclass, so plugins extend `ConnectionPluginListenable` to combine connection access with the event-emitter interface (ConnectionPlugin.ts:10-42).
3. `init` is not idempotent and carries no teardown; plugins override it, call `super.init(connection)`, and register their strophe handlers there (example: strophe.emuc.ts:44-62).
4. No namespace registration, no IQ helpers, and no state machine live in this file. It is pure plumbing.

## Rust design

No port. The Rust analogue is a trait, not a base class: `trait ConnectionPlugin { fn init(&mut self, conn: Arc<XmppConnection>) }` in the client-mirror crate (or nothing at all — the server crates wire handlers directly). The behavior contract worth recording: plugin lifecycle is init-on-connect with handler registration inside `init`, and there is no symmetric uninit; reconnection rebuilds handlers through a fresh `init` (as `strophe.emuc.ts` relies on). Keep that ordering in mind when the `xmpp` crate structures its stanza-routing layer.

## Performance opportunities

none applies. The file runs once per connection. Checklist (docs/10-performance-playbook.md#5): no allocations, copies, locks, or syscalls; nothing scales with participants or messages.

## Tests and fixtures

none. No upstream spec targets this file, and no behavior needs a fixture (docs/08-file-analysis-system.md#8).

## Open questions

none.
