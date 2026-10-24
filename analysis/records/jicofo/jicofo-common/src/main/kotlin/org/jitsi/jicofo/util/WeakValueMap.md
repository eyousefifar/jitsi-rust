---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/util/WeakValueMap.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/util/WeakValueMap.kt
lang: kt
loc: 51
kind: source
priority: 2
target: focus
subsystem: focus.runtime
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [std]
perf_items: 0
tests_to_port: ["jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/WeakValueMapTest.kt"]
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleIqRequestHandler.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/WeakValueMapTest.kt]]"
---
## Purpose

A self-cleaning map with weakly referenced values: entries whose referent was garbage-collected disappear lazily (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/util/WeakValueMap.kt:23-30).

## In the system

Sole user: `JingleIqRequestHandler.sessions`, a map of Jingle session ID to `JingleSession`, so sessions vanish when no other object holds them (jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleIqRequestHandler.kt:41; get at 44 and 59, put at 63, remove at 67).

## Behavior notes

1. Backing store is a `ConcurrentHashMap` of key to `WeakReference`; `get` returns null once collection happens but the stale entry remains until a clean pass (WeakValueMap.kt:30, 33-35).
2. `maybeClean` removes dead entries on every 100th `get`/`put`/`containsKey` call; `values()` always forces a full clean first (WeakValueMap.kt:27-28, 33-46, 49-50).
3. `containsKey` is true only when the referent is still live (WeakValueMap.kt:40-42).
4. `remove` returns the referent, detaching it from the map (WeakValueMap.kt:43).
5. The clean counter `i` is not synchronized; it is best-effort and races are harmless (WeakValueMap.kt:31, 49).

## Rust design

Rust has no weak references in std and the pattern maps to ownership: the Jingle request handler keeps `HashMap<String, JingleSessionHandle>` and removes entries explicitly when a session terminates (upstream already removes at JingleIqRequestHandler.kt:67; the weak reference only covers leak paths). decision: port as an adapted explicit-lifetime registry; if true weak semantics ever prove necessary, the `weak-table` crate is the fallback. Port `WeakValueMapTest` against the adapted registry's add/lookup/remove/expiry-equivalent behavior.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Drop the every-100th-op clean scan; removal is explicit | Removes a periodic O(n) scan from the IQ path | low | Checklist item 1: the scan is avoidable work per message once ownership replaces GC (docs/10-performance-playbook.md#5). |

## Tests and fixtures

Port `jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/WeakValueMapTest.kt`, adapted to the explicit registry (store, lookup, remove, idempotent remove). No fixtures.

## Open questions

1. Does any code rely on the weak reference clearing while a session is still logically alive (a leak-tolerant path)? Resolve by checking `JingleSession` lifecycle at port time; if none, explicit removal is fully equivalent. blocked: port-time check of JingleSession lifecycle for weak-clear reliance; if none, explicit removal is equivalent
