---
id: lib-jitsi-meet:modules/xmpp/ChatRoom.clientRequirements.spec.ts
repo: lib-jitsi-meet
path: modules/xmpp/ChatRoom.clientRequirements.spec.ts
lang: ts
loc: 194
kind: test
priority: 2
target: client
subsystem: client.xmpp
status: done
decision: port
risk: low
requirements: [R-cl-003]
touchpoints: [clientrequirements]
rust_crates: []
perf_items: 0
tests_to_port: ["modules/xmpp/ChatRoom.clientRequirements.spec.ts"]
fixtures_needed: ["clientrequirements/"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[lib-jitsi-meet:service/xmpp/XMPPEvents.ts]]"
---
## Purpose

Tests `ChatRoom.onClientRequirements`: parsing the focus's `<client-requirements>` IQ into a `CLIENT_REQUIREMENTS_RECEIVED` event.

## In the system

Karma unit test. It builds real IQ XML (`<client-requirements action xmlns="jitsi:client-requirements">` with `<missing-feature>` children) and calls the handler on a ChatRoom prototype instance whose focus JID is known (lib-jitsi-meet:modules/xmpp/ChatRoom.clientRequirements.spec.ts:24-48).

## Behavior notes

1. A valid IQ emits one `CLIENT_REQUIREMENTS_RECEIVED` event with `{ action, features }` where each feature has `details`, `feature` (from `var`), `level`, `name`, `url` (lib-jitsi-meet:modules/xmpp/ChatRoom.clientRequirements.spec.ts:50-71).
2. Sender validation: IQs from another occupant, from the bare room JID, or when the focus is unknown are ignored (lib-jitsi-meet:modules/xmpp/ChatRoom.clientRequirements.spec.ts:96-123).
3. Content validation: no action, unknown action, missing-feature without `var` or `level`, unexpected level, and IQs with no valid or no missing-feature elements are all ignored (lib-jitsi-meet:modules/xmpp/ChatRoom.clientRequirements.spec.ts:124-192).

## Rust design

`<client-requirements>` is a wire element of the focus protocol (docs/04 section 3, `<clientrequirements>` + `<missing-feature>`). Port the parsing and validation rules into `crates/protocol` (model) and `crates/focus` (sender-side conformance). The `level: hard|soft` distinction drives client UI only.

## Performance opportunities

None applies. One IQ per enforcement change (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port all nine validation cases into `crates/protocol`. Fixture `analysis/fixtures/clientrequirements/` holds the reject and warn IQs.

## Open questions

none.
