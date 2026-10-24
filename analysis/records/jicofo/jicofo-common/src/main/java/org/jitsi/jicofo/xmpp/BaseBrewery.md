---
id: jicofo:jicofo-common/src/main/java/org/jitsi/jicofo/xmpp/BaseBrewery.java
repo: jicofo
path: jicofo-common/src/main/java/org/jitsi/jicofo/xmpp/BaseBrewery.java
lang: java
loc: 425
kind: source
priority: 1
target: focus
subsystem: control.brewery
status: done
decision: port
risk: medium
requirements: [R-fc-002, R-fc-006]
touchpoints: ["MUC presence (RFC 6121 MUC)", "stats presence (http://jitsi.org/protocol/colibri)", "jibri-status (http://jitsi.org/protocol/jibri)"]
rust_crates: [tokio, tracing]
perf_items: 2
tests_to_port: ["jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/JibriDetectorTest.kt"]
fixtures_needed: ["brewery/"]
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppProvider.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoom.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomListener.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeMucDetector.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriDetector.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jigasi/JigasiDetector.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppConfig.kt]]"
---
## Purpose

`BaseBrewery` is the client side of the brewery pattern (R-fc-006). It joins one MUC room per service pool and tracks each service instance through the presence extension that the instance publishes (jicofo:jicofo-common/src/main/java/org/jitsi/jicofo/xmpp/BaseBrewery.java:34-44). It holds the instance list, the join/leave lifecycle, and the reconnect logic. Subclasses add only the status callback and the offline callback.

## In the system

Three subclasses exist: `BridgeMucDetector` (element `stats`, namespace `http://jitsi.org/protocol/colibri`; forwards to `BridgeSelector.addJvbAddress`/`removeJvbAddress`) (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeMucDetector.kt:41-53), `JibriDetector` (element `jibri-status`; keeps its own availability map for selection) (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriDetector.kt:48, 89-117), and `JigasiDetector` (element `stats` from `ColibriStatsExtension`; filters instances by region, graceful shutdown, transcription, and load) (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jigasi/JigasiDetector.kt:42, 154-166). Each detector constructs the brewery with its `XmppProvider` and brewery MUC JID, then calls `init()`; `JicofoServices` wires this per configured brewery JID (see the [[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeMucDetector.kt]] record). `init()` registers the brewery as an `XmppProvider.Listener` and calls `maybeStart` (BaseBrewery.java:123-128). The MUC machinery comes from `XmppProvider.createRoom` and `ChatRoom` (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppProvider.kt:276; jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoom.kt:29-40).

## Behavior notes

1. State: a `CopyOnWriteArrayList<BrewInstance>` of instances, the brewery MUC JID, the joined `ChatRoom`, and the extension element name and namespace to filter presence by (BaseBrewery.java:63-78). `BrewInstance` holds the occupant JID and one mutable `status` extension (BaseBrewery.java:405-424).
2. `maybeStart` starts only when the room is not joined and the XMPP provider is registered (BaseBrewery.java:133-139).
3. `registrationChanged` is `synchronized`. On register: cancel the reconnect timeout; if the TCP connection exists and the stream did not resume, `stop()` first, then `maybeStart()`. On unregister: schedule a `stop()` after `XmppConfig.service.getReplyTimeout()` (default 15 s) (BaseBrewery.java:155-181; jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppConfig.kt:120; jicofo:jicofo-common/src/main/resources/reference.conf:157). The stop on non-resume rebuilds the room after a stream break so missed presences get re-delivered on rejoin.
4. `start()` creates the room, adds the listener, and joins. On any Smack failure it cleans the room up and schedules a `maybeStart` retry after the same reply timeout, because no provider event will fire again (BaseBrewery.java:191-222).
5. `stop()` leaves the room and, in a `finally`, clears `chatRoom` and removes every instance, which fires `notifyInstanceOffline` for each (BaseBrewery.java:227-247).
6. Member events map to instance events: `memberJoined` and `memberPresenceChanged` run `processMemberPresence`; `memberLeft` and `memberKicked` remove the instance for that occupant JID (BaseBrewery.java:249-287; jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomListener.kt:21-25).
7. `processMemberPresence` skips a null presence, and skips presence without the configured extension element in the configured namespace (BaseBrewery.java:296-315).
8. `processInstanceStatusChanged` finds the instance by occupant JID; a new JID adds a `BrewInstance`, an existing JID replaces its `status` in place. Both paths then call the abstract `onInstanceStatusChanged` (BaseBrewery.java:325-341).
9. Removal always logs and calls the abstract `notifyInstanceOffline` (BaseBrewery.java:388-393).
10. Read helpers: `isAnyInstanceConnected`, `getInstanceCount`, and a filtered `getInstanceCount` over the live list (BaseBrewery.java:115-118, 343-351).
11. `find` is a linear scan of the instance list by JID equality (BaseBrewery.java:368-374).
12. Thread model: `registrationChanged` takes the instance monitor; the MUC listener callbacks run on Smack threads; the instance list is a copy-on-write list, so iteration during `stop()` removal is safe. `BrewInstance.status` writes are unsynchronized (BaseBrewery.java:68, 155, 227, 336).
13. The reconnect timer runs on the global scheduled pool of 3 threads (BaseBrewery.java:176-179; jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/TaskPools.kt:39-42).

## Rust design

One generic `Brewery<S>` per (xmpp connection, brewery room), where `S` is the parsed status payload (bridge stats, jibri status, jigasi stats). Ownership: a tokio task owns the room; the detector holds a handle and receives typed events (`InstanceStatus { jid, status }`, `InstanceOffline(jid)`, `Stopped`) through an `mpsc` channel. This replaces the two-callback abstract methods and keeps call order deterministic.

Lifecycle as an explicit state machine: `Idle`, `Joining`, `Joined`, `WaitingReconnect`. Provider registration events and the 15 s reply timeout drive transitions; port facts 3-5 exactly, including stop-before-rejoin when the stream did not resume, and the self-scheduled retry after a failed join. Use `tokio::time::sleep` instead of the scheduled pool (fact 13).

The instance store is a `HashMap<Jid, S>` inside the task, so the copy-on-write list and the unsynchronized `status` field (fact 12) disappear. Lookup becomes O(1) instead of the linear `find` (fact 11); the list stays tiny, so this is hygiene, not a hot path. Wire behavior is unchanged: MUC join, presence filtering by element and namespace, and the offline notification on leave, kick, and connection loss.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per presence: one extension parse per presence, one list copy per mutation on the copy-on-write list (BaseBrewery.java:68, 331-337). Presence rate is low (per service instance status change), so the count does not matter, but the port removes the copy anyway via task-owned state.
2. Copies: the COW list copies the backing array per add/remove (BaseBrewery.java:68). Zero in the port.
3. Locks per item: `registrationChanged` synchronized plus COW internal locks (BaseBrewery.java:155). The port has none; channel handoff replaces them.
4. Syscalls: none beyond XMPP I/O, which the connection layer owns.
5. At 10x scale (10x service instances per brewery, say 100 bridges): `find` becomes a 100-element scan per presence; still trivial. The first thing to break is the shared 3-thread scheduled pool under many breweries timing out at once (fact 13). The port uses per-task timers.
6. Applied techniques: none from sections 2-4 apply directly; this is a low-rate control-plane actor. The relevant design rule is docs/09#3.2-style bounded queues: the event channel gets a small bound so a status storm backpressures instead of growing.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Task-owned `HashMap` instance store with channel events | Removes COW copies and lock use per presence; O(1) lookup | low | Checklist items 2-3: the COW list copies on every mutation and the synchronized block serializes reconnect with presence handling for no correctness gain at this rate |
| Per-task `tokio` timers instead of the global scheduled pool | No shared-pool contention when many breweries reconnect at once | low | Checklist item 5: at 10x breweries, one XMPP server restart schedules N stops on 3 threads; tokio timers cost a wakeup each and no thread |

## Tests and fixtures

Port `JibriDetectorTest.kt` for the shared brewery path: it drives `processMemberPresence` with a fake `ChatRoomMember` whose presence returns a `JibriStatusPacketExt`, and covers add-instance, status update, and the add/update/offline event order (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/JibriDetectorTest.kt:121-162). `DebugStateTest.kt` exercises the same entry point through `JigasiDetector` (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/DebugStateTest.kt:69); port its presence-handling assertions with the detector. The MUC join/leave and reconnect logic (facts 3-5) has no upstream test; cover it with the fixtures below. Fixture `brewery/`: a MUC presence stanza with a `stats` extension (bridge), one with `jibri-status`, one without the expected extension, and the expected add/update/offline event sequences. The fixture gates R-fc-006 and the risk: medium rating.

## Open questions

1. Whether a duplicate MUC join for an existing room (`RoomExistsException`) can ever occur in production, since `start()` only runs when `chatRoom == null`. The catch treats it like any failure and retries. Resolve by reading `ChatRoomImpl` join semantics when porting the MUC client. Currently unverified. resolved: start() only runs when chatRoom == null, so the RoomExistsException catch is belt-and-braces (dead in production); keep the retry handling in the port
2. Whether the MUC member list delivery on join replays presences in an order that matters to `JibriDetector`'s availability map. Resolve when porting `ChatRoomImpl`. resolved: the availability map is a per-occupant upsert, so join replay order is not observable in JibriDetector; no ordering dependency
