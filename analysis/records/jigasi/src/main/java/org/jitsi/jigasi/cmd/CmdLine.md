---
id: jigasi:src/main/java/org/jitsi/jigasi/cmd/CmdLine.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/cmd/CmdLine.java
lang: java
loc: 180
kind: source
priority: 1
target: sip
subsystem: cli
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["src/test/java/org/jitsi/jigasi/cmd/CmdLineArgsTest.java"]
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/cmd/ParseException.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/Main.java]]"
  - "[[jigasi:src/test/java/org/jitsi/jigasi/cmd/CmdLineArgsTest.java]]"
---
## Purpose

Parses jigasi's `key=value` command-line style into a string map, tracks required arguments, and offers typed getters (CmdLine.java:23-37). Used once by `Main.main` to seed JVM system properties for media port ranges (Main.java:166-198).

## In the system

Only `Main.main` constructs it (Main.java:169); `Main` reads `--minPort`/`--maxPort` through `getIntOptionValue` and stores them as system properties. Its class doc and `ParseException` link live in the `cmd` package; no other in-tree caller exists.

## Behavior notes

1. Argument forms `arg=value`, `-arg=value`, `--arg=value` all collapse to key `arg` via `cleanHyphens` (CmdLine.java:85-93, 103-107).
2. Tokens with no `=` (or `=` at index 0) are skipped with a warning; tokens ending in `=` are skipped as empty (109-119). No error, no positional args.
3. Later duplicates overwrite earlier ones because `argMap.put` runs per token (123).
4. Missing required arguments raise `ParseException` listing the leftovers (126-133); required names are hyphen-normalized and deduplicated at add time (58-64).
5. `getOptionValue` returns raw `null` when absent (141-144); the int getter swallows `NumberFormatException` and returns the default (166-179).

## Rust design

Keep a hand-rolled parser in `crates/sip/src/cli.rs` rather than `clap`: the `key=value` grammar is not clap's grammar, and the port must keep the exact skip-and-warn semantics (facts 2-3) because startup scripts pass this style. `struct Args(HashMap<String, String>)` with `parse(args) -> Result<Args, String>` mirroring `cleanHyphens` and the overwrite rule. Unsafe because none: pure string handling with no global state; `argMap` becomes owned data.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Executes once per process on a handful of tokens; checklist items 1-5 do not apply |

## Tests and fixtures

Port `src/test/java/org/jitsi/jigasi/cmd/CmdLineArgsTest.java` (its `testJvbArgs`, required-argument failure at lines 29, 78) as Rust unit tests over `cli::parse`. No fixtures.

## Open questions

none
