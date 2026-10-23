---
id: lib-jitsi-meet:modules/version/ComponentsVersions.ts
repo: lib-jitsi-meet
path: modules/version/ComponentsVersions.ts
lang: ts
loc: 66
kind: source
priority: 2
target: client
subsystem: client.core
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: ["componentversions"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.emuc.ts]]"
---
## Purpose

`ComponentsVersions` tracks focus component versions advertised through the `versions` presence command (lib-jitsi-meet:modules/version/ComponentsVersions.ts:7-27).

## In the system

Created by `JitsiConference`; registers an `emuc` command listener for `versions`.

## Behavior notes

1. Versions are accepted only from the focus MUC jid; anything else is warned and dropped (lib-jitsi-meet:modules/version/ComponentsVersions.ts:36-43).
2. Each `<component name=...>version</component>` child updates the map only when the value changed (lib-jitsi-meet:modules/version/ComponentsVersions.ts:45-53).
3. The element is the `componentversions` presence payload documented in docs/04; the `focus` and `bridge` crates are the producers.

## Rust design

No port. Behavior reference for the `focus` crate: the versions element shape and the focus-only trust rule above define what clients accept.

## Performance opportunities

None applies. One presence element per focus update (docs/10-performance-playbook.md#5).

## Tests and fixtures

Fixture: one focus presence carrying `versions` for xmpp-crate conformance. Not required by this record alone.

## Open questions

none
