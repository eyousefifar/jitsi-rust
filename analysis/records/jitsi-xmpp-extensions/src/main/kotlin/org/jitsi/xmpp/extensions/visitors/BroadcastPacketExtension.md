---
id: jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/visitors/BroadcastPacketExtension.kt
repo: jitsi-xmpp-extensions
path: src/main/kotlin/org/jitsi/xmpp/extensions/visitors/BroadcastPacketExtension.kt
lang: kt
loc: 44
kind: source
priority: 1
target: protocol
subsystem: protocol.focus
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["broadcast@jitsi:visitors"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["jitsi-xmpp-extensions/src/test/kotlin/org/jitsi/xmpp/extensions/visitors/VisitorsIqTest.kt"]
fixtures_needed: ["visitors/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/visitors/VisitorsIq.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorsManager.kt]]"
---
## Purpose

The `<broadcast enabled="..."/>` child of a visitors IQ: a boolean flag on the focus-to-component channel, listed alongside connect-vnode/disconnect-vnode in the protocol inventory (docs/04-protocol-reference.md#3 row `<visitors>`; jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/visitors/BroadcastPacketExtension.kt:26-34).

## In the system

jicofo models and parses it through `VisitorsIq.getBroadcastExtension` (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/visitors/VisitorsIq.kt:48-49) and enforces at most one per IQ (VisitorsIq.kt:102-104), but no jicofo code constructs it today — the only in-tree producers are the tests (grep over `reference/jicofo` and `reference/lib-jitsi-meet` finds no constructor use). `VisitorsIq.registerProviders` registers its provider (jitsi-xmpp-extensions:.../VisitorsIq.kt:68-72).

## Behavior notes

1. One required attribute `enabled`; a missing attribute is a hard parse error (jitsi-xmpp-extensions:.../BroadcastPacketExtension.kt:37-44; VisitorsIqTest.kt:78-89).
2. The value parses with Kotlin `String.toBoolean()`: "true" (any case) is true, every other string including "1" is false, never an error (jitsi-xmpp-extensions:.../BroadcastPacketExtension.kt:42).
3. More than one broadcast child in one IQ fails the whole IQ parse (jitsi-xmpp-extensions:.../VisitorsIq.kt:102-104; VisitorsIqTest.kt:90-102).
4. No in-tree sender exists; which component emits `broadcast` and with which semantics is unverified from the clones.

## Rust design

`Broadcast { enabled: bool }` in `crates/protocol` as a visitors-IQ payload variant. Parse leniently per fact 2 to stay wire-compatible with odd senders; enforce the single-child rule in the visitors IQ parser (fact 3).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: one boolean attribute per IQ. No data path. |

## Tests and fixtures

Covered by `VisitorsIqTest.kt` (valid round-trip, missing-enabled error, two-broadcast error). Fixture with the VisitorsIq record (`visitors/`).

## Open questions

1. Who sends `broadcast` on live deployments and what `enabled=false` means to the receiver. Resolve from `mod_visitors_component.lua`/`mod_fmuc.lua` behavior on a live system or upstream git history; the clones show no sender. resolved: no sender in the corpus: jicofo only reads the autoEnableBroadcast config (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:297; jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/visitors/VisitorsConfig.kt:39) and no BroadcastPacketExtension write exists in jicofo or the prosody plugins (grep); the enabled=false semantics stay a live-observation question (blocker named)
