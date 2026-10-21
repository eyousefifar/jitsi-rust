---
id: jitsi-meet:resources/prosody-plugins/mod_firewall/test.lib.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_firewall/test.lib.lua
lang: lua
loc: 75
kind: source
priority: 1
target: xmpp
subsystem: xmpp.firewall.testing
status: done
decision: port
risk: low
requirements: [R-xs-024]
touchpoints: ["firewall/chains/deliver event"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["firewall/rules/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_firewall/mod_firewall.lua]]"
---

## Purpose

Offline rule harness for the firewall DSL. `prosodyctl mod_firewall test rules.pfw` loads the rule scripts, reads an XML stanza stream on stdin, runs each stanza through the `deliver` chain, prints stanzas that pass, and prints a dropped/passed summary (jitsi-meet:resources/prosody-plugins/mod_firewall/test.lib.lua:1-75).

## In the system

The engine's `module.command` dispatches `test` here (mod_firewall.lua:696-699). The harness calls the engine's `load_unload_scripts` directly (test.lib.lua:29).

## Behavior notes

1. The harness stubs `net.http.request` with a synchronous `ssl.https` call so http LIST definitions work offline (jitsi-meet:resources/prosody-plugins/mod_firewall/test.lib.lua:12-25).
2. Each input line feeds an XMPP stream parser rooted at `jabber:client`; a parse error aborts with a line number (test.lib.lua:55-65).
3. A stanza fires the `firewall/chains/deliver` event with a bare session object. A nil return counts as passed and prints the stanza; only truthy returns count as dropped — a `false` return (the DEFAULT verdict) passes (test.lib.lua:42 `if not module:fire_event(...)`) (test.lib.lua:41-49).
4. Session replies print to stderr through a stub `session.send` (test.lib.lua:51-54).
5. The summary prints total processed, passed, dropped, and input line count (test.lib.lua:67-74).

## Rust design

Port as the `xmpp::firewall` test binary: read a `.pfw` script, compile rules, then stream `quick-xml`-parsed stanzas from stdin through the deliver chain and print verdicts in the same format. This becomes the golden-test driver for the whole firewall family: fixture pairs of script plus stanza input assert dropped or passed exactly as fact 3 defines.

## Performance opportunities

none applies. Offline tooling; not on any server path.

## Tests and fixtures

No upstream spec; this file is itself a test tool. Fixtures under `firewall/rules/` (see the engine record) must be consumable by this harness shape so upstream behavior stays reproducible against a real Prosody when needed.

## Open questions

none.
