---
id: jigasi:src/main/java/org/jitsi/jigasi/sip/SipInfoJsonProtocol.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/sip/SipInfoJsonProtocol.java
lang: java
loc: 343
kind: source
priority: 1
target: sip
subsystem: sip.info-json
status: done
decision: port
risk: high
requirements: [R-fc-008]
touchpoints: ["json-message@http://jitsi.org/protocol/jitsi-meet"]
rust_crates: [serde, serde_json, tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: ["sip-info-json/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AudioModeration.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipGatewaySession.java]]"
---
## Purpose

`SipInfoJsonProtocol` builds and sends the JSON payloads that jigasi exchanges with the SIP leg over SIP INFO. It is the wire-visible contract between the `sip` crate and stock Jitsi SIP clients. Two JSON dialects live here: an `{i, t, d}` numeric-type dialect and a `{type, data, id}` string-type dialect.

## In the system

`SipGatewaySession` owns one instance per session (jigasi:src/main/java/org/jitsi/jigasi/SipGatewaySession.java:307, 417) and wraps `sendJson` (SipGatewaySession.java:1323-1345). `AudioModeration` sends mute and AV-moderation messages through it (jigasi:src/main/java/org/jitsi/jigasi/AudioModeration.java:287-297, 458, 555, 677-688) and parses the incoming side against its `MESSAGE_TYPE` constants (AudioModeration.java:233-242, 244-299). Incoming JSON enters at `SipGatewaySession.onJSONReceived` (SipGatewaySession.java:838-871). `JvbConference` sends the visitor-off notification directly (jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java:2696).

## Behavior notes

1. Wire dialect A header: `i` is a message id, `t` an integer type, `d` optional data (SipInfoJsonProtocol.java:72-77). Types defined: `LOBBY_JOINED=3`, `REQUEST_ROOM_ACCESS=4`, `LOBBY_LEFT=5`, `LOBBY_ALLOWED_JOIN=6`, `LOBBY_REJECTED_JOIN=7`, `AV_MODERATION_ENABLED=8`, `AV_MODERATION_APPROVED=9`, `AV_MODERATION_DENIED=10`, `SIP_CALL_HEARTBEAT=11`, `SIP_CALL_VISITOR=12`, `SIP_CALL_IS_LIVE=15`; values 1, 2, 13, 14 are unassigned (SipInfoJsonProtocol.java:57-70).
2. The four lobby notifications carry only `i` and `t`, no `d` (SipInfoJsonProtocol.java:160-205). The lobby state machine sends them from SipGatewaySession.java:1374, 1395, 1416, 1437.
3. `REQUEST_ROOM_ACCESS` is inbound only; its `d.pwd` is the lobby password (SipInfoJsonProtocol.java:141-153). AudioModeration routes it to `jvbConference.onPasswordReceived` (AudioModeration.java:237-241).
4. `AV_MODERATION_ENABLED` carries `d` as a bare boolean; `APPROVED` and `DENIED` carry only `t` (SipInfoJsonProtocol.java:262-298).
5. `SIP_CALL_HEARTBEAT` carries only `t` (SipInfoJsonProtocol.java:305-312). Inbound heartbeats short-circuit in `onJSONReceived` and answer through the call heartbeat mechanism without reaching AudioModeration (SipGatewaySession.java:852-857); outbound heartbeats are periodic (SipGatewaySession.java:1794).
6. `SIP_CALL_VISITOR` carries `d` as a boolean: sent `true` when the SIP peer is demoted to a visitor (SipGatewaySession.java:1188) and `false` when promoted back (JvbConference.java:2696). `SIP_CALL_IS_LIVE` carries `d` as a boolean for the not-live queue notice (SipInfoJsonProtocol.java:334-342; SipGatewaySession.java:1232).
7. Wire dialect B: `createSIPJSON` emits `{type, data, id}` where `id` is a fresh UUID or the echoed request id (SipInfoJsonProtocol.java:215-222). `muteRequest` has `data.audio` (SipInfoJsonProtocol.java:249-255); `muteResponse` adds `status` of `OK` or `FAILED` and echoes the request's id (SipInfoJsonProtocol.java:232-241). AudioModeration answers muteRequest and applies mute response per AudioModeration.java:256-298.
8. `sendJson` delegates to `jitsiMeetTools.sendJSON` with param `VIA=SIP.INFO`, which selects the SIP INFO transport (SipInfoJsonProtocol.java:114-133). On failure it logs the message id and rethrows (SipInfoJsonProtocol.java:121-132).
9. The `i` counter is per instance, starts at 0, and increments on every created dialect-A message (SipInfoJsonProtocol.java:82, 102-105). Because the instance is per session, ids are per-session, not global.
10. Inbound numbers parse as `Long` in json-simple; every reader casts `(Long)` before `intValue()` (SipGatewaySession.java:853; AudioModeration.java:226, 235). A non-integer or missing `t` is skipped, not an error.

## Rust design

Two serde enums, one per dialect, so the wire shapes stay exact. Dialect A: `InfoMessage { i: u32, t: MessageType, #[serde(skip_serializing_if = "Option::is_none")] d: Option<JsonPayload> }` with `MessageType` carrying the exact discriminants of fact 1 via `#[serde(rename = "3")]`-style tagging on `t` as a plain integer. Dialect B: `MuteMessage` enum with `MuteRequest { data: MuteData, id: String }` and `MuteResponse { data: MuteData, id: String, status: MuteStatus }`. `JsonPayload` covers the three observed shapes: object `{pwd}`, bare boolean, absent.

The `i` counter lives in the per-session actor as an owned `u64`, replacing the instance field (fact 9). `sendJson` maps to the session actor's `send_info` command; the `VIA=SIP.INFO` param is an internal routing hint, not wire content, and drops from the Rust type (fact 8). Inbound parsing tolerates missing fields like upstream does (fact 10): unknown `t` values log and drop, they never fail the session.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. Checklist (docs/10#5): 1. allocations: one small JSON object per event; events are per state change, not per packet. 2. copies: one serialize into the SIP INFO body. 3. locks: none; the counter is single-owner in the port. 4. syscalls: none here; the SIP transport owns the socket. 5. at 10x: heartbeat and lobby events stay rare; nothing breaks. 6. techniques: none; this is a control-plane serializer, not a data path.

## Tests and fixtures

Reason tests_to_port is empty: no upstream test targets this file (grep over `reference/jigasi/src/test` finds none). Acceptance checks: a fixture set `sip-info-json/` with one golden body per type of facts 1-7 (lobby x4, room-access, av-mod x3, heartbeat, visitor both values, is-live both values, mute request/response both statuses). Port-level tests: id counter sequences 0,1,2 per session (fact 9); inbound unknown-type drop (fact 10); muteResponse id echo (fact 7). `risk: high` is justified by wire parity; the fixtures are the gate.

## Open questions

1. Whether the `d` value of `AV_MODERATION_ENABLED` serializes as JSON `true`/`false` on the wire exactly as a bare boolean (json-simple `put` with `Boolean` does); confirm against a captured SIP INFO body before freezing the fixture. blocked: needs live capture or deployment survey — not statically answerable
2. Whether any stock client depends on `i` strictly increasing or merely unique; upstream only asserts the counter behavior (SipInfoJsonProtocol.java:102-105). Resolve by reading the client SDKs if a fixture disagrees. blocked: reading the client sdks if a fixture disagrees — not answerable statically in this pass

## 