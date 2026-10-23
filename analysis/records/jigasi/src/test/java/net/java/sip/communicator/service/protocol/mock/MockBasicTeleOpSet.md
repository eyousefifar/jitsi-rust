---
id: jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockBasicTeleOpSet.java
repo: jigasi
path: src/test/java/net/java/sip/communicator/service/protocol/mock/MockBasicTeleOpSet.java
lang: java
loc: 149
kind: test
priority: 2
target: sip
subsystem: sip.testing
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockCall.java]]"
  - "[[jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockProtocolProvider.java]]"

---
## Purpose

Mock `OperationSetBasicTelephony`: creates incoming/outgoing mock calls and tracks active ones.

## In the system

The telephony surface jigasi's gateway code calls; `mockIncomingGatewayCall` simulates a SIP INVITE carrying a Jitsi room name.

## Behavior notes

1. `createCall` builds a `MockCall` with one `MockCallPeer` and fires outgoing-call events (jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockBasicTeleOpSet.java:45-60).
2. `createIncomingCall`/`mockIncomingGatewayCall` build incoming calls whose peers the gateway answers; the room name rides on the call for the gateway to read (jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockBasicTeleOpSet.java:111-149).
3. Answer/hold/hangup manipulate peer state without any media (jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockBasicTeleOpSet.java:62-99).

## Rust design

No port. In Rust, `crates/sip` tests drive the gateway with an async call-trait object; the incoming-INVITE-with-room-header intent moves into those tests.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
