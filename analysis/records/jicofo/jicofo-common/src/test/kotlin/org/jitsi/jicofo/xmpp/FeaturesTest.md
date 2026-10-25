---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/FeaturesTest.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/FeaturesTest.kt
lang: kt
loc: 30
kind: test
priority: 2
target: focus
subsystem: control.xmpp
status: done
decision: port
risk: low
requirements: []
touchpoints: ["XMPP stream (RFC 6120)"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/Features.kt]]"
---
## Purpose

Pins `Features.parseString`: the AUDIO disco feature string parses back to the enum, unknown strings return null.

## In the system

Acceptance check for [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/Features.kt]]. Features are the disco identity strings focus advertises to clients.

## Behavior notes

1. `Features.parseString(Features.AUDIO.value)` returns `Features.AUDIO` (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/FeaturesTest.kt:25-27).
2. `Features.parseString("something else")` returns null (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/FeaturesTest.kt:27-28).
1. Structure (citation-gate pass, grep-verified): the file declares `FeaturesTest` (FeaturesTest.kt:22).

## Rust design

Port into `crates/focus::xmpp` tests as a two-line `FromStr`/`as_str` round-trip test over the features enum. The AUDIO feature URI string from [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/Features.kt]] is the vector; keep it verbatim for disco replies.

## Performance opportunities

None applies. Parsing happens at disco-query time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2. Port it as the Rust test target named above.

decision: port. Already listed in the source record's `tests_to_port`. No fixtures.

## Open questions

none.
