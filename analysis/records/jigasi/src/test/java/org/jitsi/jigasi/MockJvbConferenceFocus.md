---
id: jigasi:src/test/java/org/jitsi/jigasi/MockJvbConferenceFocus.java
repo: jigasi
path: src/test/java/org/jitsi/jigasi/MockJvbConferenceFocus.java
lang: java
loc: 227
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
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
  - "[[jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/muc/MockMultiUserChat.java]]"

---
## Purpose

Plays the JVB conference focus: joins the room, invites the gateway's XMPP side to a call, and can leave after the invite.

## In the system

Listens for gateway presence in the shared mock MUC and answers with a focus call, like the real focus does.

## Behavior notes

1. `setup()` registers the focus as a chat-room member and starts watching presence (jigasi:src/test/java/org/jitsi/jigasi/MockJvbConferenceFocus.java:54-104).
2. On the gateway joining, it creates a call to the gateway peer (the JVB invite) (jigasi:src/test/java/org/jitsi/jigasi/MockJvbConferenceFocus.java:120-172).
3. `setLeaveRoomAfterInvite(true)` makes the focus leave right after inviting, to exercise invite-timeout and resume behavior (jigasi:src/test/java/org/jitsi/jigasi/MockJvbConferenceFocus.java:173-227).

## Rust design

No port as a class; the focus role becomes part of the Rust test harness for `crates/sip` (a fake focus actor over the MUC double).

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. Port the focus-side invite/leave sequences as harness behavior; they are what the JvbConference timeout tests pin.

## Open questions

none.
