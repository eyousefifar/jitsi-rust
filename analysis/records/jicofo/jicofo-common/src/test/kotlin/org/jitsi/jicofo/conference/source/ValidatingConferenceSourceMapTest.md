---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMapTest.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMapTest.kt
lang: kt
loc: 417
kind: test
priority: 2
target: focus
subsystem: control.source-signaling
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMap.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSet.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMapTest.kt]]"

---
## Purpose

Acceptance spec for source-map validation: which source signaling is accepted, rejected, and removable.

## In the system

Drives `tryToAdd`/`tryToRemove` on [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMap.kt]]. These semantics gate what the focus forwards to bridges; they are the port target for `crates/focus` source validation.

## Behavior notes

1. SSRC -1, 0, and 2^32 throw `InvalidSsrcException` (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMapTest.kt:218-227).
2. Per-user SSRC and SSRC-group limits throw `SsrcLimitExceededException`/`SsrcGroupLimitExceededException` both in one add and across multiple adds (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMapTest.kt:228-278).
3. A duplicate SSRC throws `SsrcAlreadyUsedException` whether re-advertised by the same or another endpoint, regardless of media type (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMapTest.kt:279-305).
4. A group whose members lack an MSID throws `RequiredParameterMissingException`; differing MSIDs inside a group throw `GroupMsidMismatchException` (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMapTest.kt:306-328).
5. A group referencing an unsignaled SSRC throws `ValidationFailedException`; Fid groups must have exactly 2 SSRCs or `InvalidFidGroupException` (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMapTest.kt:329-361).
6. MSID conflicts throw `MsidConflictException` across endpoints and within one endpoint's ungrouped sources, but audio and video may share an MSID (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMapTest.kt:362-448).
7. Empty SSRC groups are silently dropped on accept (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMapTest.kt:450-465).
8. Removal accepts the full set, sources-only (groups assumed), or a subset; removing unknown sources, foreign endpoints' sources, groups without sources, or subsets that break MSID grouping throws (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMapTest.kt:467-539).

## Rust design

Port the validator as an eager `try_add`/`try_remove` returning `Result<EndpointSourceSet, ValidationError>` with one error variant per exception above. Keep the audio/video MSID-sharing exception; stock clients rely on it.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. Port every context as a Rust test over `crates/focus::conference::source`. Vectors: the SSRC edge values -1/0/2^32 (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMapTest.kt:219) and the sim+3xFid set at lines 163-179. No wire fixtures needed.

## Open questions

none.
