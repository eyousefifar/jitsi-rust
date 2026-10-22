---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ktor/exception/Exceptions.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/ktor/exception/Exceptions.kt
lang: kt
loc: 48
kind: source
priority: 2
target: focus
subsystem: control.rest
status: done
decision: port
risk: low
requirements: [R-fc-010]
touchpoints: []
rust_crates: [axum]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ktor/Application.kt]]"
---

## Purpose

The REST error type hierarchy and the global ktor exception handler (Exceptions.kt:26-48).

## In the system

Thrown across the REST surface: `BadRequest`/`Forbidden`/`InternalError`/`MissingParameter` from route handlers (Application.kt:161-183, 267-302), the `MoveFailedException` family from `LoadRedistributor` translated into `NotFound`/`BadRequest` (Application.kt:338-346). `ExceptionHandler.handle` is installed via ktor StatusPages (Application.kt:91-95).

## Behavior notes

1. Hierarchy: `JicofoKtorException` sealed base; `BadRequest` (open), `NotFound`, `Forbidden`, `InternalError`; `MissingParameter extends BadRequest` (Exceptions.kt:26-33).
2. Handler mapping: `BadRequest` -> 400 with plain-text message, `Forbidden` -> 403 (no body), `InternalError` -> 500 with message, everything else -> 500 with message (Exceptions.kt:36-43).
3. `NotFound` is not matched by the handler and falls into the `else` branch, so "Bridge not found" / "Conference not found" from the move endpoints return HTTP 500, not 404 (Exceptions.kt:36-43 with Application.kt:341-344). This is an upstream defect; parity-first keeps the 500 for wire-compatibility with existing scripts, but the Rust port should implement it via an explicit `NotFound -> 404` arm and record the difference (decide at port review).
4. Messages are plain text (`ContentType.Text.Plain`), body `"Error"` when the message is null (Exceptions.kt:45-47).

## Rust design

One `RestError` enum in `crates/focus::rest` implementing `IntoResponse`. Keep the message strings ("Bad request: ...", "Not found: ...", "Missing parameter: ...") byte-identical for parity.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Error path only. |

## Tests and fixtures

No upstream test. Unit test the mapping table, including the `NotFound` fallthrough case above, so the parity decision is visible in code.

## Open questions

none
