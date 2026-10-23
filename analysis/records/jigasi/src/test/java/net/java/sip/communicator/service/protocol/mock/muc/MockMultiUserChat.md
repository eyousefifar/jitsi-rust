---
id: jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/muc/MockMultiUserChat.java
repo: jigasi
path: src/test/java/net/java/sip/communicator/service/protocol/mock/muc/MockMultiUserChat.java
lang: java
loc: 535
kind: test
priority: 2
target: sip
subsystem: sip.testing
status: done
decision: drop (test double).
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/muc/MockMucShare.java]]"
  - "[[jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/muc/MockRoomMember.java]]"
  - "[[jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/muc/MockMultiUserChatOpSet.java]]"
  - "[[jigasi:src/test/java/org/jitsi/jigasi/MockJvbConferenceFocus.java]]"

---
## Purpose

Full in-memory MUC `ChatRoom` fake: joins, member presence, roles, messages, invites, listeners.

## In the system

The XMPP-side room double used by the gateway tests; instances sharing a `MockMucShare` see each other's members.

## Behavior notes

1. Join variants record the nickname and mark joined; leave reverses (jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/muc/MockMultiUserChat.java:75-118).
2. `mockOwnerJoin`/`mockJoin`/`mockLeave` drive member presence events to listeners (jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/muc/MockMultiUserChat.java:118-162).
3. Local user role and nickname are settable; member and local role listeners are tracked (jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/muc/MockMultiUserChat.java:199-277).
4. Messages: `createMessage` plus `sendMessage` dispatch to message listeners (jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/muc/MockMultiUserChat.java:328-346).

## Rust design

No port. In `crates/sip` tests the JVB room side is an actor fed by test events; keep the presence/role/message event semantics that JvbConference reacts to.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: drop (test double).. Nothing to port; the behaviors JvbConference depends on are pinned by CallsHandlingTest.

## Open questions

none.
