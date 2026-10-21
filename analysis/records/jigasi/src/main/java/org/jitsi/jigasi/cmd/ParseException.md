---
id: jigasi:src/main/java/org/jitsi/jigasi/cmd/ParseException.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/cmd/ParseException.java
lang: java
loc: 34
kind: source
priority: 1
target: sip
subsystem: cli
status: done
decision: replace
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/cmd/CmdLine.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/Main.java]]"
---

## Purpose

A checked exception thrown when command-line parsing hits a required argument that was not supplied (ParseException.java:23-34). It carries only a message.

## In the system

`CmdLine.parse` throws it (CmdLine.java:103, 130); `Main.main` declares it and lets it abort startup (Main.java:166, 169). The test `CmdLineArgsTest` asserts the missing-required-args case (src/test/java/org/jitsi/jigasi/cmd/CmdLineArgsTest.java:78). Note `SipGatewaySession.java:664` catches `java.text.ParseException` (via the `java.text.*` import at SipGatewaySession.java:40), a different class.

## Behavior notes

1. Single message-only constructor; no cause, no error code (ParseException.java:30-33). All context lives in the formatted string (CmdLine.java:130-132).

## Rust design

Replaced by the process error path: `fn parse_args(args) -> Result<Args, String>` in `crates/sip/src/main.rs` (or a small `cli` module), with the missing-arguments message text kept byte-identical for log parity ("Some of required arguments were not specified: [...]", CmdLine.java:130-132). Exit path prints to stderr and exits non-zero. The replacement is safe because the exception has no catch sites in-tree besides `main` (fact: only Main.java:166 declares it).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Runs once at process start |

## Tests and fixtures

Covered by the `CmdLineArgsTest` cases listed in the `CmdLine` record (missing required argument). No fixture.

## Open questions

none
