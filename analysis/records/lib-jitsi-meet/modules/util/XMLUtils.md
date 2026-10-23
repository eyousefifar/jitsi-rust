---
id: lib-jitsi-meet:modules/util/XMLUtils.ts
repo: lib-jitsi-meet
path: modules/util/XMLUtils.ts
lang: ts
loc: 239
kind: source
priority: 2
target: client
subsystem: client.util
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/util/OTel.ts]]"
  - "[[lib-jitsi-meet:modules/proxyconnection/ProxyConnectionService.js]]"
---
## Purpose

DOM-based XML helpers: namespaced-aware `findAll`/`findFirst` selectors, attribute get/set, text get/set, child access, and a `parseXML` that surfaces parser errors (lib-jitsi-meet:modules/util/XMLUtils.ts:10-135).

## In the system

The parsing substrate for non-Strophe XML paths: `ProxyConnectionService`, `OTel`, recording utils, and moderator responses.

## Behavior notes

1. `findAll` supports the `:scope>` selector form and `[*|xmlns='...']` attribute matching, which is how the library finds namespaced jingle children without Strophe (lib-jitsi-meet:modules/util/XMLUtils.ts:36-55).
2. `parseXML` detects `parsererror` elements and logs, returning the document anyway (lib-jitsi-meet:modules/util/XMLUtils.ts:10-30).

## Rust design

No port. The `protocol` crate's XML model (likely `quick-xml` or `xsd`-generated types) replaces DOM selection; this file documents the selector vocabulary the JS records reference in citations.

## Performance opportunities

None applies. Signaling-rate XML parsing of small documents (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream reference test: `XMLUtils.spec.ts` (other agent's batch). No new fixtures required.

## Open questions

none
