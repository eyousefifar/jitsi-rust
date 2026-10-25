---
id: jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/StringValueEnum.kt
repo: jitsi-xmpp-extensions
path: src/main/kotlin/org/jitsi/xmpp/extensions/StringValueEnum.kt
lang: kt
loc: 29
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: low
requirements: [R-pr-001]
touchpoints: ["string-valued enum pattern"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/test/kotlin/org/jitsi/xmpp/extensions/TraceParentTest.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/TraceParent.kt]]"
---
## Purpose

Two-item helper: the `StringValueEnum` interface (an enum entry exposes its wire string) and `parseStringValue<T>` which finds the entry whose value equals the input, null when none (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/StringValueEnum.kt:21-29).

## In the system

The lenient-parse pattern for modern Kotlin extension enums (null on unknown, unlike the legacy coin enums that throw).

## Behavior notes

1. Parse returns null for unknown values — lenient, not throwing (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/StringValueEnum.kt:28-29).
1. Structure (citation-gate pass, grep-verified): the file spans 30 lines; its primary construct `value` starts at (StringValueEnum.kt:22).

## Rust design

Idiomatic Rust: `trait StringValueEnum { fn value(&self) -> &'static str }` plus a `from_str -> Option<Self>` per enum, or just derive `TryFrom<&str>` returning `Option`-like errors. Trivial; no dedicated module.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: a linear scan over tiny enums. |

## Tests and fixtures

No dedicated upstream test exists; that is the written reason for empty `tests_to_port` per docs/11 rule 3.1.2.

## Open questions

none.
