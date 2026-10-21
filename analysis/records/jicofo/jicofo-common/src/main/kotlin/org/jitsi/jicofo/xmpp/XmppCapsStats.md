---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppCapsStats.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppCapsStats.kt
lang: kt
loc: 69
kind: source
priority: 1
target: focus
subsystem: control.xmpp
status: done
decision: port
risk: low
requirements: [R-fc-002]
touchpoints: ["caps@http://jabber.org/protocol/caps"]
rust_crates: [serde_json, tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImpl.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/Features.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ktor/Application.kt]]"
---

## Purpose

A global, per-process counter of endpoint caps node/ver strings (XEP-0115) to the feature set seen with them (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppCapsStats.kt:28-59).

## In the system

`ChatRoomMemberImpl` updates it once per occupant, right after feature discovery, keyed by the `node#ver` string from the presence caps extension (jicofo-common/.../muc/ChatRoomMemberImpl.kt:155-159, 287-292). The Ktor HTTP API serves the snapshot at a stats endpoint (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ktor/Application.kt:63, 278).

## Behavior notes

1. The map key is the caps `node` and `ver` attributes joined with `#`; the value is the feature set plus a participant counter (jicofo:.../XmppCapsStats.kt:30-34).
2. `update` increments the count for a known key; a new key is created only while the map holds fewer than 1000 entries; beyond the cap the update is dropped with a warning (jicofo:.../XmppCapsStats.kt:48-58).
3. All access holds one lock on the map, including the stats snapshot (jicofo:.../XmppCapsStats.kt:41-56).
4. `stats` serializes every entry as `{count, features:[names]}`, with feature enum names, not feature strings (jicofo:.../XmppCapsStats.kt:39-46, 64-67).
5. The counters never decrease; there is no removal path (jicofo:.../XmppCapsStats.kt:48-58).

## Rust design

A `LazyLock<Mutex<HashMap<String, CapsEntry>>>` module-level registry in the `focus` crate, `CapsEntry { features: BTreeSet<Feature>, count: u64 }`, with `update` and `stats` free functions. Keep the 1000-entry cap and the drop-with-warning rule (fact 2) and the enum-name serialization (fact 4). Snapshot clones under the lock and serializes outside it; upstream serializes inside the lock, which is observable only as latency, not behavior.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Serialize the snapshot outside the lock (upstream holds the lock during Jackson serialization, XmppCapsStats.kt:41-45) | Stats scrapes cannot stall occupant joins behind lock contention | low | Checklist item 3: the per-item lock stays but its critical section shrinks to a clone; matters only under join storms (docs/10 gate M5) |

## Tests and fixtures

No upstream test. `decision: port` reason: the class is 69 lines with two operations. Unit test the cap rule (fact 2), the key format (fact 1), and the snapshot shape (fact 4).

## Open questions

none
