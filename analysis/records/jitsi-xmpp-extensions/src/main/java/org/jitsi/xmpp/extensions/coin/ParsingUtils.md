---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/ParsingUtils.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/coin/ParsingUtils.java
lang: java
loc: 61
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["coin text helper"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/DescriptionProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/MediaProvider.java]]"
---
## Purpose

Text reader for coin providers: advance until END_ELEMENT, return the last TEXT_CHARACTERS seen, null when none (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/ParsingUtils.java:37-60). Dead package helper.

## In the system

Used by `DescriptionProvider`, `MediaProvider`, `ConferenceMediumProvider`, `StateProvider`, `UserProvider`, `EndpointProvider`, `UserLanguagesProvider`. No external consumer.

## Behavior notes

1. Returns null when the element is empty (END_ELEMENT arrives with no TEXT event) — callers assign null into typed fields (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/ParsingUtils.java:43-59).
2. Multiple text chunks: last one wins, no concatenation (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/ParsingUtils.java:49-52).

## Rust design

Drop with the package. (The live equivalent of this pattern in `crates/protocol` collects and concatenates text properly — see the ConferenceIqProvider record's design.)

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: dead code, no data path. |

## Tests and fixtures

None to port.

## Open questions

none.
