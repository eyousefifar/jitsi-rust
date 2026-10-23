---
id: jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManagerTest.kt
repo: jicofo
path: jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManagerTest.kt
lang: kt
loc: 595
kind: test
priority: 2
target: focus
subsystem: control.topology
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
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]]"
  - "[[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/mock/TestColibri2Server.kt]]"

---
## Purpose

Main colibri2 session spec: allocation across bridges, relay pairing, bridge failure handling, endpoint tracking, ICE restart generation tagging, and connects lifecycle.

## In the system

The central acceptance suite for [[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]], run against the fake colibri2 bridge.

## Behavior notes

1. Single bridge: allocate creates the conference, remove expires it when the last participant leaves (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManagerTest.kt:199-223).
2. Two bridges: relays are created on both with complementary active/passive transports, and each participant appears as a remote endpoint on the peer relay (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManagerTest.kt:225-278).
3. If a bridge expired the conference out of band: removal fails the session for re-invite, allocation reports the session's participants, but the bridge is not marked non-operational (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManagerTest.kt:280-327).
4. A failing bridge: reports its participants, expires the relay, keeps remaining bridges (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManagerTest.kt:329-347).
5. Recently-added-endpoint counters per bridge: increment on allocate, do not decrease on remove, decay after the configured interval, reset on session re-create (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManagerTest.kt:349-379).
6. ICE restart: the bridge's rotated transport is relayed to the participant; subsequent participant answers are tagged with the restart's ICE generation; repeats and pre-restart transports are not re-tagged; out-of-order and generation-less transports are dropped (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManagerTest.kt:381-514).
7. Connects lifecycle: `hasConnects` tracks transcriber/translator presence, fires `connectsChanged`, survives session expiry, and a translator URL with no requests reports no connects (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManagerTest.kt:517-584).

## Rust design

Port as the `crates/focus` session manager actor: per-bridge session state machines, relay transport exchange, generation-tag map for ICE restarts, and connect diffing. This spec is the primary acceptance gate for colibri2 signaling against `crates/bridge`.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. Vectors: the two-bridge relay setup, ICE generation sequences 1->2 with stale drops (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManagerTest.kt:489-513), and connects events. Needs colibri2 `conference-modify` XML fixtures.

## Open questions

none.
