---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/MucTest.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/MucTest.kt
lang: kt
loc: 94
kind: test
priority: 2
target: focus
subsystem: focus.muc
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
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppProvider.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/InPlaceExecutors.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/PendingExecutor.kt]]"

---
## Purpose

Spec for `Muc` room lifecycle: creation, duplicate-JID refusal, and handover between room instances.

## In the system

Tests the `Muc` type inside [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppProvider.kt]] with [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt]] instances.

## Behavior notes

1. Creating a second room with an active JID throws `RoomExistsException` (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/MucTest.kt:56-58).
2. After a room leaves, the same JID is creatable again (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/MucTest.kt:59-62).
3. A new room stores the previous instance's `leftFuture` and waits for it while the old room is still leaving (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/MucTest.kt:63-78).
4. A finished leave does not chain a wait (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/MucTest.kt:79-83), and a stale second leave must not evict the new room (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/MucTest.kt:84-91).

## Rust design

Port as `crates/focus` MUC registry: `create_room` returns `Err(RoomExists)` while active; handover becomes an owned `tokio::sync::watch`/`JoinHandle` the successor awaits. Rust ownership replaces the `leftFuture` bookkeeping.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
