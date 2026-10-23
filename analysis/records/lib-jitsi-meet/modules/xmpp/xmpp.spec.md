---
id: lib-jitsi-meet:modules/xmpp/xmpp.spec.ts
repo: lib-jitsi-meet
path: modules/xmpp/xmpp.spec.ts
lang: ts
loc: 93
kind: test
priority: 2
target: client
subsystem: client.xmpp
status: done
decision: port
risk: low
requirements: [R-cl-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["modules/xmpp/xmpp.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/XmppConnection.ts]]"
---
## Purpose

Tests the page-unload handling of the XMPP module: which unload events register, what fires on pagehide, and the BOSH unavailable beacon.

## In the system

Karma unit test with mocked window event registration (lib-jitsi-meet:modules/xmpp/xmpp.spec.ts:20-93).

## Behavior notes

1. Both `beforeunload` and `pagehide` register, but `unload` does not (lib-jitsi-meet:modules/xmpp/xmpp.spec.ts:47-52).
2. With beforeunload handlers disabled by config, only `pagehide` registers (lib-jitsi-meet:modules/xmpp/xmpp.spec.ts:53-58).
3. `pagehide` disconnects the connection and removes its listeners (lib-jitsi-meet:modules/xmpp/xmpp.spec.ts:59-77).
4. On BOSH the pagehide path sends the unavailable presence through a synchronous beacon request (lib-jitsi-meet:modules/xmpp/xmpp.spec.ts:78-93).

## Rust design

Browser-bound page lifecycle; no Rust port. Note for the client workstream: the unavailable beacon on unload is what makes the MUC empty fast; a Nitro client must reproduce it or leave ghost occupants (docs/06 topology notes).

## Performance opportunities

None applies. Once per page unload (docs/10-performance-playbook.md#5).

## Tests and fixtures

Keep in JS. Add the beacon behavior as a checklist item to the client workstream parity notes.

## Open questions

none.
