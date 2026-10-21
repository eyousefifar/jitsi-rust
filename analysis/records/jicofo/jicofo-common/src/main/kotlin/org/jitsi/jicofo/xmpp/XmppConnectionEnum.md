---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppConnectionEnum.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppConnectionEnum.kt
lang: kt
loc: 18
kind: source
priority: 1
target: focus
subsystem: control.xmpp
status: done
decision: port
risk: low
requirements: [R-fc-001]
touchpoints: []
rust_crates: [serde]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppConfig.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriConfig.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jigasi/JigasiConfig.kt]]"
---

## Purpose

A two-value enum naming which focus XMPP connection a subsystem uses: `Client` or `Service` (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppConnectionEnum.kt:18).

## In the system

`XmppServices.getXmppConnectionByName` maps the enum to the client or service `XmppProvider`; when no dedicated service connection is configured, both names resolve to the same provider (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt:46-52, 68-71). Config holders that pick a connection: bridge brewery (jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeConfig.kt:149), jibri (jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriConfig.kt:70), and jigasi (jicofo/src/main/kotlin/org/jitsi/jicofo/jigasi/JigasiConfig.kt:38).

## Behavior notes

1. The enum has exactly two constants, `Client` and `Service`; there is no visitor value (jicofo:.../XmppConnectionEnum.kt:18).
2. Visitor connections are selected by string name instead, through `getXmppVisitorConnectionByName` (XmppServices.kt:73).

## Rust design

`enum XmppConnection { Client, Service }` with `serde` renaming matching the config strings. Trivial port; no behavior change.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. The file is one enum declaration.

## Tests and fixtures

None needed. `decision: port` reason: it is a config surface value whose serialization must match deployment configs; covered by the `XmppConfig` tests.

## Open questions

none
