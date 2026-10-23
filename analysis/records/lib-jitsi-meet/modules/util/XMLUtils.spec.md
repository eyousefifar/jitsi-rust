---
id: lib-jitsi-meet:modules/util/XMLUtils.spec.ts
repo: lib-jitsi-meet
path: modules/util/XMLUtils.spec.ts
lang: ts
loc: 86
kind: test
priority: 2
target: client
subsystem: client.util
status: done
decision: port
risk: low
requirements: [R-cl-002]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["modules/util/XMLUtils.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/util/XMLUtils.ts]]"
  - "[[lib-jitsi-meet:test-setup-polyfill.ts]]"
---
## Purpose

Tests the XML helpers `stripXMLInvalidChars`, `getFirstChildElement`, and `getLastChildElement`.

## In the system

Karma unit test. The child-element helpers must work on both browser DOM and the xmldom DOM used on React Native, which lacks the element-traversal accessors (lib-jitsi-meet:modules/util/XMLUtils.spec.ts:71-85).

## Behavior notes

1. `stripXMLInvalidChars` strips C0 controls except tab, LF, CR; strips U+FFFE/U+FFFF; strips lone surrogates; keeps valid astral characters as surrogate pairs (lib-jitsi-meet:modules/util/XMLUtils.spec.ts:4-32).
2. The child helpers skip text and comment nodes, filter by tag name, look only at direct children, and return null for missing nodes or tag-less results (lib-jitsi-meet:modules/util/XMLUtils.spec.ts:45-69).
3. The helpers work on a bare object with only a `childNodes` array, proving no dependency on `firstElementChild` and friends (lib-jitsi-meet:modules/util/XMLUtils.spec.ts:71-85).

## Rust design

The strip rules are the XML 1.0 char validity rules; port them as a pure function over `Vec<u16>` (UTF-16) or `char` sequences with the same boundary behavior. The child helpers fold into the protocol crate's XML model navigation.

## Performance opportunities

None applies. Per-message string hygiene, not a per-packet path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port all seven strip vectors and the bare-childNodes vector into `crates/protocol` XML tests. No wire capture needed.

## Open questions

none.
