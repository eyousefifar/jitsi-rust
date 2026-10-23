---
id: jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockJitsiMeetTools.java
repo: jigasi
path: src/test/java/net/java/sip/communicator/service/protocol/mock/MockJitsiMeetTools.java
lang: java
loc: 155
kind: test
priority: 2
target: sip
subsystem: sip.testing
status: done
decision: drop (mock double).
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockProtocolProvider.java]]"

---
## Purpose

Mock `OperationSetJitsiMeetTools` (SIP and Jabber flavors): room-join notifications, JSON messages, presence extensions.

## In the system

The surface jigasi uses to join/leave the JVB room from a call and to exchange JSON with clients.

## Behavior notes

1. `mockIncomingGatewayCall` creates an incoming call bound to a room name and fires the request listener (jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockJitsiMeetTools.java:54-70).
2. `notifyJoinJitsiMeetRoom` and its leave counterpart fire events on registered `JitsiMeetRequestListener`s (jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockJitsiMeetTools.java:93-118).
3. `sendJSON` and the presence extension/status methods record calls for assertions (jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockJitsiMeetTools.java:120-151).

## Rust design

No port as such; the JSON/presence behaviors it fakes are covered by the gateway session records.

Decision rationale: this file is JVM-framework or dead-code glue with no wire-visible behavior; the surrounding records cover the behavior the port must keep. Dropped per docs/11 rule 3.1.3.
Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| None applies | - | - | Test-only file: no production data path. |

## Tests and fixtures

decision: drop (mock double).. Nothing to port.

## Open questions

none.
