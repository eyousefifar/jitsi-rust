---
id: lib-jitsi-meet:service/xmpp/XMPPEvents.ts
repo: lib-jitsi-meet
path: service/xmpp/XMPPEvents.ts
lang: ts
loc: 499
kind: source
priority: 2
target: client
subsystem: client.events
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: [MUC, Jingle]
rust_crates: []
perf_items: 0
tests_to_port: ["service/xmpp/XMPPEvents.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:JitsiConferenceEventManager.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/XmppConnection.ts]]"
---
## Purpose

String enum of every XMPP-layer event name in the client: the vocabulary between the strophe connection plugins and the conference layer.

## In the system

Consumed by `JitsiConference.ts`, `JitsiConferenceEventManager.ts`, `modules/xmpp/ChatRoom.ts`, `modules/xmpp/XmppConnection.ts`, and all connection plugins. Pure data.

## Behavior notes

1. About 116 event names prefixed `xmpp.`, covering MUC lifecycle (`MUC_JOINED`, `MUC_MEMBER_JOINED`, `MUC_DESTROYED`), Jingle (`SESSION_ACCEPT`, `CALL_INCOMING`, `SOURCE_ADD`, `SOURCE_REMOVE`), and connection state (`CONNECTION_FAILED`, `CONNECTION_RESTORED`) (lib-jitsi-meet:service/xmpp/XMPPEvents.ts:14-499, count from the enum).
2. A few names break the prefix: `PHONE_NUMBER_CHANGED = 'conference.phoneNumberChanged'` (lib-jitsi-meet:service/xmpp/XMPPEvents.ts:305).
3. `MESSAGE_RECEIVED`/`PRIVATE_MESSAGE_RECEIVED` are the events the JitsiConference message transform consumes (see JitsiConference.spec record).
4. The names are client-internal bus events; the wire counterparts are MUC presence, message, and Jingle stanzas handled by the ChatRoom and jingle plugins (docs/03 section 5).

## Rust design

Behavior reference. This is the exact event set a Nitro native XMPP core must surface to the JS layer (docs/05, C1). Keep the strings stable for R-cl-002 fallback parity.

## Performance opportunities

None applies. Constant data (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream spec pins the main members. No fixtures.

## Open questions

none.
