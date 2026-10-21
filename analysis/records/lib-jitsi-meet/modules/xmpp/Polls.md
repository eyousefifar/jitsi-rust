---
id: lib-jitsi-meet:modules/xmpp/Polls.ts
repo: lib-jitsi-meet
path: modules/xmpp/Polls.ts
lang: ts
loc: 109
kind: source
priority: 0
target: client
subsystem: client.muc
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: ["json-message", "MUC private message"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["muc/"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_polls_component.lua]]"
---

## Purpose

Client half of the polls feature. It sends poll create/answer commands as `json-message` MUC private messages to a dedicated polls XMPP component and re-emits received poll payloads on the room emitter (lib-jitsi-meet:modules/xmpp/Polls.ts:10-24, 50-107).

## In the system

`ChatRoom` constructs one `Polls` per room (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:400). `JitsiConference.getPolls()` exposes it (lib-jitsi-meet:JitsiConference.ts:5417-5420). The component address comes from disco on the connection (`xmpp.pollsComponentAddress`, lib-jitsi-meet:modules/xmpp/xmpp.ts:734-735). Incoming payloads arrive on `XMPPEvents.POLLS_EVENT`, dispatched by the ChatRoom message handler.

## Behavior notes

1. Commands are string constants in the JSON payload: `new-poll`, `answer-poll`, `old-polls`, always with `type: 'polls'` (Polls.ts:6-8, 50-81).
2. `createPoll` sends `{answers, command: new-poll, pollId, question, type}` via `sendPrivateMessage(componentAddress, ..., 'json-message', true)` (Polls.ts:50-62).
3. `answerPoll` sends booleans per option (`Array<boolean>`), not ids (Polls.ts:70-81).
4. `_handleMessages` switches on `payload.command` and re-emits on the main room emitter: `POLLS_RECEIVE_EVENT` for new and old polls (old ones flagged `history: true`, spread per poll), `POLLS_ANSWER_EVENT` for answers (Polls.ts:88-107).
5. `isSupported()` is true only when the disco found a polls component (Polls.ts:32-34). `dispose()` removes the listener; it does not clear the room emitter otherwise (Polls.ts:39-41).

## Rust design

No port. Server obligation for `crates/xmpp`: a polls component that accepts these three JSON commands in `json-message` bodies addressed to the component JID and replies with `new-poll` and `old-polls` payloads of the same shape (fact 4). This belongs to the jitsi-meet Prosody plugins port (docs/03-control-plane.md). Wire note: the payload is a raw JSON string inside a MUC message body element, so no XML schema exists to port; the JSON keys are the contract.

## Performance opportunities

None applies: message-per-user-interaction traffic with no data path (docs/10-performance-playbook.md#5 items 1-4). Poll history delivery at scale is a component-side concern, not this file.

## Tests and fixtures

No upstream `Polls.spec.ts` exists in reference/lib-jitsi-meet/modules/xmpp/. Required fixture, `muc/` set: one incoming `json-message` per command of fact 4, plus one outgoing `new-poll`. These gate the polls component port.

## Open questions

1. Which Prosody plugin serves this component (not part of `resources/prosody-plugins/` grep done in this pass; unverified). Resolve by locating the component implementation before the `crates/xmpp` polls work starts.
