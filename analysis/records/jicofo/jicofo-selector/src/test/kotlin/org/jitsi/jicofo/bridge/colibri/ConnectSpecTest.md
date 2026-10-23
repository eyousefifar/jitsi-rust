---
id: jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ConnectSpecTest.kt
repo: jicofo
path: jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ConnectSpecTest.kt
lang: kt
loc: 87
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
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ConnectSpec.kt]]"

---
## Purpose

Spec for `ConnectSpec` -> colibri2 `Connect` XML mapping and change detection.

## In the system

Pins [[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ConnectSpec.kt]]: field carriage, create/expire markers, and `sameAs` semantics.

## Behavior notes

1. `toConnect` carries id, url, type=TRANSLATOR, exports, requests, headers, ping; audio=true; create/expire default false (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ConnectSpecTest.kt:37-53).
2. create/expire are set by argument (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ConnectSpecTest.kt:54-59).
3. `sameAs` ignores export/request ordering but is sensitive to set content, url, headers, and ping (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ConnectSpecTest.kt:62-85).

## Rust design

Port `ConnectSpec` as a struct in `crates/focus` with `to_connect(create: bool, expire: bool) -> ConnectElement` (colibri2 element from `crates/protocol`) and order-insensitive equality over sorted source-name lists.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
