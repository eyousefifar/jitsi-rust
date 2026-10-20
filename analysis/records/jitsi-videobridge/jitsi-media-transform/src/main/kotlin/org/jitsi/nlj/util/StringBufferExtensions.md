---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StringBufferExtensions.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StringBufferExtensions.kt
lang: kt
loc: 21
kind: source
priority: 0
target: bridge
subsystem: media.util
status: done
decision: drop
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/NodeStatsBlock.kt]]"
---

## Purpose

One extension on Java `StringBuffer`: `appendLnIndent(numSpaces, msg)` appends the given number of spaces, then the message, then a newline (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StringBufferExtensions.kt:19-21).

## In the system

The only consumer is `NodeStatsBlock.prettyPrint`, which uses it three times to indent the block name and nested statistics (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/NodeStatsBlock.kt:21, 145, 154, 160). Verified by grep of the whole clone.

## Behavior notes

1. The indent is `"{numSpaces spaces}{msg}\n"`; nothing else happens (StringBufferExtensions.kt:19-21).

## Rust design

Reason for `drop`: the helper exists because Java `StringBuffer` has no indent formatting. Rust's `std::fmt` covers it natively: `writeln!(f, "{:indent$}{}", "", msg, indent = num_spaces)` inside the `NodeStatsBlock` port. The observable output string is identical, so dropping the file is safe. Stats rendering is off the packet path and runs on demand.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1)-(4) trivial string append, no locks or syscalls. (5) nothing at scale. (6) none applies.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | string formatting helper on the debug path (docs/10#5 item 6) |

## Tests and fixtures

Written reason for the empty list: no upstream test targets this file; `NodeStatsBlock`'s own tests cover the rendered output.

## Open questions

- none
