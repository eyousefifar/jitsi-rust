---
id: jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Exceptions.kt
repo: jicofo
path: jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Exceptions.kt
lang: kt
loc: 39
kind: source
priority: 0
target: focus
subsystem: control.colibri2
status: done
decision: port
risk: low
requirements: [R-fc-005]
touchpoints: ["conference-modified@jitsi:colibri2"]
rust_crates: [thiserror]
perf_items: 0
tests_to_port:
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManagerTest.kt"
fixtures_needed: ["colibri2/error-responses"]
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriSessionManager.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java]]"
---

## Purpose

The exception taxonomy for Colibri2 allocation. Each type tells the caller whether to retry elsewhere, re-invite participants, or give up. The taxonomy drives the failure-recovery flows of [[jicofo:.../ColibriV2SessionManager.kt]].

## In the system

`BridgeSelectionFailedException` and `ColibriAllocationFailedException` are declared on `ColibriSessionManager.allocate` (jicofo:.../ColibriSessionManager.kt:49-50). The manager throws all five types in `handleResponse` and `doAllocate` (jicofo:.../ColibriV2SessionManager.kt:610-613, 686-696, 740-823). `ParticipantInviteRunnable` catches them and cancels the invite (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java:220-243). Error responses follow docs/02-media-plane.md#8 item 8.

## Behavior notes

1. `BridgeSelectionFailedException` means no bridge was available (jicofo:.../Exceptions.kt:18-19).
2. `ColibriAllocationFailedException` carries a `removeBridge` flag (default false) (jicofo:.../Exceptions.kt:21-24).
3. `ColibriStateOutOfSyncException` extends it with `removeBridge=true`: jicofo's view of the session disagrees with the bridge's, the bridge is healthy, the session is removed and participants re-invited, so it is recoverable and logged as a warning, not an error (jicofo:.../Exceptions.kt:26-31; jicofo:.../ColibriV2SessionManager.kt:701-707).
4. `ConferenceAlreadyExistsException` and `ColibriConferenceNotFoundException` are the two concrete out-of-sync cases, thrown on `conflict` + `conference_already_exists` and `item_not_found` + `conference_not_found` respectively (jicofo:.../Exceptions.kt:33-39; jicofo:.../ColibriV2SessionManager.kt:765-769, 785-788).
5. The caller's recovery split: `BridgeSelectionFailed` and `ColibriStateOutOfSync` cancel without re-invite (the manager already triggered re-invites for the latter); other `ColibriAllocationFailed` also cancels (jicofo:.../ParticipantInviteRunnable.java:222-243).

## Rust design

Not classes but one `ColibriAllocError` enum in `crates/focus`: `BridgeSelectionFailed`, `Timeout`, `BadRequest`, `ItemNotFound`, `ConferenceNotFound`, `ConferenceAlreadyExists`, `GracefulShutdown`, `BridgeFailed`, plus a `remove_bridge: bool` on the variants where the manager acts on it. Model the subtype relation (facts 3-4) with enum variants carrying a flag, not nested types, and keep the warn-vs-error log split (fact 3) in the manager. `thiserror` gives the messages. The taxonomy is the contract with the invite flow; keep variant names aligned with the Kotlin names for traceability.

## Performance opportunities

None applies. Exception construction is off any hot path (docs/10 section 5 item 6); allocation failure handling runs at failure frequency, not per message.

## Tests and fixtures

`ColibriV2SessionManagerTest` drives each exception branch through `handleResponse`. Fixture `colibri2/error-responses`: IQ error stanzas for `bad_request`, `item_not_found` with and without `conference_not_found`, `conflict` with and without reasons, and `service_unavailable` with `graceful_shutdown` (jicofo:.../ColibriV2SessionManager.kt:747-816).

## Open questions

none
