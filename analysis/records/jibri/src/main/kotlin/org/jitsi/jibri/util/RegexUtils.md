---
id: jibri:src/main/kotlin/org/jitsi/jibri/util/RegexUtils.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/util/RegexUtils.kt
lang: kt
loc: 34
kind: source
priority: 1
target: recorder
subsystem: recorder.util
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [regex, once_cell]
perf_items: 0
tests_to_port: []
fixtures_needed: ["ffmpeg-output/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/OutputParser.kt]]"
---

## Purpose

Shared regex fragment constants for parsing ffmpeg output lines. They are building blocks, not matchers: `OutputParser` composes them into its classification patterns.

## In the system

One main-tree consumer: the ffmpeg `OutputParser` imports `ONE_OR_MORE_DIGITS`, `ONE_OR_MORE_NON_SPACES`, and `ZERO_OR_MORE_SPACES` and composes them into its field, encoding-line, and exited-line patterns (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/OutputParser.kt:19-21, 68-75).

## Behavior notes

1. Twelve `const` fragments are defined: `DIGIT`, `ONE_OR_MORE_DIGITS`, `DECIMAL`, `STRING`, `DATA_SIZE`, `TIMESTAMP`, `BITRATE`, `SPEED`, `SPACE`, `NON_SPACE`, `ZERO_OR_MORE_SPACES`, `ONE_OR_MORE_NON_SPACES` (jibri:src/main/kotlin/org/jitsi/jibri/util/RegexUtils.kt:21-34).
2. Composition happens at Kotlin compile time through string templates, so `DECIMAL` is literally `\d+(\.\d+)?` and `TIMESTAMP` is `\d+\:\d+\:\d+\.\d+` (RegexUtils.kt:25, 28). The built strings are plain regex syntax.
3. Only three fragments are used in the main tree, all by the ffmpeg `OutputParser` (fact under In the system). `DECIMAL`, `STRING`, `DATA_SIZE`, `TIMESTAMP`, `BITRATE`, and `SPEED` have no main or test usage (grep of `reference/jibri/src`, 2026-10-21); they are carried-over parser vocabulary.
4. There is no matching logic here at all: no anchoring, no flags, no compilation (RegexUtils.kt:20-34). Anchoring semantics live in the consumer (OutputParser.md fact 3).

## Rust design

Port as `pub const` string fragments next to the ffmpeg output parser in the recorder crate, then compose into `once_cell::sync::Lazy` statics exactly as the OutputParser record specifies. Port the three used fragments verbatim; carry the six unused ones as dead constants only if the OutputParser port needs them for parity checks — otherwise drop them with a comment. Kotlin's template composition becomes `const` concatenation (`concat!` or format at Lazy init), which produces identical patterns.

## Performance opportunities

None applies. Constants are free; compilation cost is the consumer's problem and is fixed there (OutputParser.md performance table).

## Tests and fixtures

No direct upstream test. The fragments are pinned indirectly by `OutputParserTest.kt`, listed in the OutputParser record. Fixtures reuse `ffmpeg-output/` from that record. Reason `tests_to_port` is empty.

## Open questions

none.
