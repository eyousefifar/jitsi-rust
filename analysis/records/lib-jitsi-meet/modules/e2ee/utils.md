---
id: lib-jitsi-meet:modules/e2ee/utils.ts
repo: lib-jitsi-meet
path: modules/e2ee/utils.ts
lang: ts
loc: 16
kind: source
priority: 1
target: client
subsystem: client.e2ee
status: done
decision: drop
risk: low
requirements: [R-pr-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/e2ee/Context.ts]]"
---

## Purpose

`utils.ts` exports one function, `isArrayEqual`, a constant-time-independent byte array comparison (lib-jitsi-meet:modules/e2ee/utils.ts:4-15).

## In the system

No importer exists in the tree. A grep over all `ts` and `js` files for `isArrayEqual` and for imports of `./utils` under `modules/e2ee` returns only the definition (utils.ts:4, verified by grep 2026-10-21). The file is dead code in this tree. Comparison of key bytes in this package uses `lodash isEqual` instead (OlmAdapter.js:685, 721).

## Behavior notes

1. `isArrayEqual` returns false on length mismatch, then compares byte by byte (utils.ts:4-15).
2. It is not constant time; the loop exits at the first differing byte. Do not reuse it for secret comparison in security-sensitive code.

## Rust design

Drop. Reason (docs/11 section 3.1 rule 4): the function has no callers, and Rust has `slice:: PartialEq` for the same result. If a future record needs a byte compare for keys, use constant-time comparison (`subtle` or `ring::constant_time`) rather than porting this helper.

## Performance opportunities

None applies. Dead code.

## Tests and fixtures

No test, no fixture. Nothing to port.

## Open questions

none.
