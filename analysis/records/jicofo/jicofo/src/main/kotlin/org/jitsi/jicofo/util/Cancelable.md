---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/util/Cancelable.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/util/Cancelable.kt
lang: kt
loc: 22
kind: source
priority: 2
target: focus
subsystem: control.util
status: done
decision: adapt
risk: low
requirements: [R-fc-004]
touchpoints: []
rust_crates: [tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt]]"
---

## Purpose

One-method interface `fun cancel()` (Cancelable.kt:20-22). It lets the conference cancel a pending invite without knowing the runnable type.

## In the system

The only real consumer is `Participant`: `inviteRunnable: Cancelable?` is set when an invite is scheduled and cancelled or completed through `setInviteRunnable`/`inviteRunnableCompleted` (Participant.kt:114, 156, 173).

## Behavior notes

1. The interface carries no result and no idempotency contract; implementers tolerate repeated cancels (Cancelable.kt:20-22).
2. `ParticipantInviteRunnable` implements it; cancellation abandons the in-flight invite (Participant.kt call sites; unverified deeper flow).

## Rust design

`decision: adapt`: no trait needed. Model the pending invite as a `tokio::task::JoinHandle` or a `tokio_util::sync::CancellationToken` stored on `Participant`; `abort()`/`cancel()` covers the semantics. The trait exists only because Java lacks sum types for handles.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Marker interface. |

## Tests and fixtures

Covered by the invite-cancellation tests of the Participant port.

## Open questions

none
