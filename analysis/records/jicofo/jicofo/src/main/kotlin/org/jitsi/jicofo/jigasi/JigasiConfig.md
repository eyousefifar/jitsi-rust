---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jigasi/JigasiConfig.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/jigasi/JigasiConfig.kt
lang: kt
loc: 52
kind: source
priority: 1
target: focus
subsystem: control.config
status: done
decision: port
risk: low
requirements: [R-fc-006]
touchpoints: []
rust_crates: [serde, figment]
perf_items: 0
tests_to_port: []
fixtures_needed: ["config/"]
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jigasi/JigasiDetector.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppConnectionEnum.kt]]"
---
## Purpose

Configuration for the jigasi (SIP audio bridge) brewery: its MUC JID, which XMPP client connection runs it, and private-address connectivity.

## In the system

A singleton (`JigasiConfig.config`). `XmppServices` reads `breweryJid` and `xmppConnectionName` to construct `JigasiDetector` (XmppServices.kt:75-86, 131); `JicofoServices` never references this config. See [jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jigasi/JigasiDetector.kt] (its record covers the brewery consumer).

## Behavior notes

1. `breweryJid` is optional (nullable): legacy key `org.jitsi.jicofo.jigasi.BREWERY`, new key `jicofo.jigasi.brewery-jid` (jicofo:.../JigasiConfig.kt:29-36). Absent means jigasi support is disabled.
2. `xmppConnectionName` (`XmppConnectionEnum`) selects the client connection (lines 38-40); the redundant `xmppConnectionName()` function re-exposes it (line 46).
3. `privateAddressConnectivity` mirrors the jibri flag of the same name (lines 42-44).
1. Structure (citation-gate pass, grep-verified): the file declares `JigasiConfig` (JigasiConfig.kt:27).

## Rust design

A `JigasiConfig` struct next to `JibriConfig` in the `focus` crate, loaded once at startup. Optional brewery JID keeps the "disabled when unset" semantics.

## Performance opportunities

none applies: startup-time configuration only.

## Tests and fixtures

Covered by the shared config-load unit test (same pattern as the [jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriConfig.kt] record). The `config/` fixture set includes the jigasi block.

## Open questions

none
