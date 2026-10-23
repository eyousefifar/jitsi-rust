---
id: lib-jitsi-meet:JitsiConference.spec.ts
repo: lib-jitsi-meet
path: JitsiConference.spec.ts
lang: ts
loc: 481
kind: test
priority: 2
target: client
subsystem: client.conference
status: done
decision: port
risk: low
requirements: [R-cl-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["JitsiConference.spec.ts"]
fixtures_needed: ["p2p-fallback/"]
links:
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:JitsiConferenceEventManager.ts]]"
  - "[[lib-jitsi-meet:service/RTC/TransportCost.ts]]"
  - "[[lib-jitsi-meet:JitsiConferenceEvents.ts]]"
---
## Purpose

Behavior test for two `JitsiConference` concerns: the ChatRoom-to-conference message event transform, and the P2P quality fallback decision logic.

## In the system

The message tests build a mock conference, wrap it in `JitsiConferenceEventManager`, capture the ChatRoom listeners, fire `XMPPEvents.MESSAGE_RECEIVED` and `PRIVATE_MESSAGE_RECEIVED`, and check the emitted `JitsiConferenceEvents` payloads (lib-jitsi-meet:JitsiConference.spec.ts:9-272). The P2P tests call prototype methods against minimal stand-ins (lib-jitsi-meet:JitsiConference.spec.ts:273-481).

## Behavior notes

1. The ChatRoom `MESSAGE_RECEIVED` listener forwards the message to the conference emitter with the participant id taken from the JID resource, preserving ts, displayName, isVisitor, messageId, source, and replyToId (lib-jitsi-meet:JitsiConference.spec.ts:88-117).
2. The visitor and token source variants keep the `source` field through the transform; the no-display-name variant tolerates `undefined` extension fields (lib-jitsi-meet:JitsiConference.spec.ts:119-272).
3. `_shouldBeInP2PMode` returns true for a single peer and false once `_p2pFallbackLatched` is set; the latch is one-way (lib-jitsi-meet:JitsiConference.spec.ts:278-297).
4. `_checkP2PTransportCost` needs two consecutive samples where the P2P path is TCP-relayed and the JVB path is cheaper (`RELAY_TCP` vs `DIRECT`/`RELAY_UDP`) before it emits `_P2P_FALLBACK_NEEDED` with reason `TCP_RELAY`; a null cost or a non-TCP P2P path never falls back, and one good sample resets the streak (lib-jitsi-meet:JitsiConference.spec.ts:362-436).

## Rust design

No port of the client class. The message transform and the fallback threshold are behavior oracles. The `source-frame-height`-free message shape and the `_P2P_FALLBACK_NEEDED` semantics belong to the client Nitro workstream; the TransportCost comparison table ports directly as a data-driven Rust test.

## Performance opportunities

None applies. Pure control-flow tests with no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port the TransportCost decision table (six cost pairs plus streak-reset cases) into the client Rust core test suite as `p2p_transport_cost` cases. Fixture `analysis/fixtures/p2p-fallback/` holds the table. The message transform vectors port as plain unit tests.

## Open questions

none.
