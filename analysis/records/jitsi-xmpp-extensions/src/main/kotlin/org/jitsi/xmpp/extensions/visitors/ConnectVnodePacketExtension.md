---
id: jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/visitors/ConnectVnodePacketExtension.kt
repo: jitsi-xmpp-extensions
path: src/main/kotlin/org/jitsi/xmpp/extensions/visitors/ConnectVnodePacketExtension.kt
lang: kt
loc: 45
kind: source
priority: 1
target: protocol
subsystem: protocol.focus
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["connect-vnode@jitsi:visitors"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["jitsi-xmpp-extensions/src/test/kotlin/org/jitsi/xmpp/extensions/visitors/VisitorsIqTest.kt"]
fixtures_needed: ["visitors/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/visitors/VisitorsIq.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorsManager.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_visitors_component.lua]]"
---

## Purpose

The `<connect-vnode vnode="..."/>` child of a visitors IQ. The focus sends it to the visitors component to attach one visitor node (an XMPP domain shard) to a conference (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/visitors/ConnectVnodePacketExtension.kt:26-34).

## In the system

Producer: `JitsiMeetConferenceImpl` sends one in a `VisitorsIq` through `VisitorsManager.sendIqToComponent` when a redirected visitor arrives and broadcasting is enabled (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:2203-2207). Consumer: `mod_visitors_component.lua` iterates `connect-vnode` children of an incoming visitors IQ (jitsi-meet:resources/prosody-plugins/mod_visitors_component.lua:324-326). Registration rides with `VisitorsIq.registerProviders` (jitsi-xmpp-extensions:.../VisitorsIq.kt:58-62).

## Behavior notes

1. One required attribute `vnode`, a free-form string with no validation (jitsi-xmpp-extensions:.../ConnectVnodePacketExtension.kt:26-34).
2. A missing `vnode` is a hard parse error, `RequiredAttributeMissingException` (lines 38-45; VisitorsIqTest.kt:58-67).
3. The vnode value equals the node of the visitor MUC room the focus joined (jicofo:.../JitsiMeetConferenceImpl.java:2203-2207 passes `node`).
4. Multiple connect-vnode children in one IQ are allowed; the component loops over them (mod_visitors_component.lua:324-326), and the model keeps a list (jitsi-xmpp-extensions:.../VisitorsIq.kt:40-42).

## Rust design

`ConnectVnode { vnode: String }` in `crates/protocol` as a visitors-IQ payload variant. Empty-string vnode stays legal (only absence errors, fact 2).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: one attribute per visitor redirect event. No data path. |

## Tests and fixtures

Covered by `VisitorsIqTest.kt` (round-trip with `vnode='v1'`, missing-vnode error). Fixture with the VisitorsIq record (`visitors/`).

## Open questions

none.
