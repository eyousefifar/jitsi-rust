---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/SsrcGroupSemantics.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/SsrcGroupSemantics.kt
lang: kt
loc: 36
kind: source
priority: 1
target: focus
subsystem: control.source-signaling
status: done
decision: port
risk: low
requirements: [R-fc-004]
touchpoints: ["ssrc-group (urn:xmpp:jingle:apps:rtp:ssma:0)"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSetTest.kt"]
fixtures_needed: ["source-signaling/"]
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSet.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMap.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/SsrcGroup.kt]]"
---

## Purpose

The enum of supported SSRC grouping semantics: `Sim` for simulcast and `Fid` for RTX flow ID (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/SsrcGroupSemantics.kt:21-27). Unknown semantics are rejected at parse time, so the focus never stores a group it cannot reason about.

## In the system

Only [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/SsrcGroup.kt]] parses and prints it. `SsrcGroup.fromPacketExtension` wraps the parse failure in `IllegalArgumentException` (SsrcGroup.kt:51-57). The simulcast stripper and the validator branch on the two values (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSet.kt:264, 270; jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMap.kt:263).

## Behavior notes

1. `toString` uppercases the name, so XML carries `SIM` and `FID` (SsrcGroupSemantics.kt:28).
2. `fromString` matches case-insensitively and throws `NoSuchElementException` for any other string (SsrcGroupSemantics.kt:31-35).
3. There are exactly two supported values. FEC grouping (`FEC` semantics, present in some client signaling) is not modeled and would fail parsing. Unverified beyond this file; the error path is the observable behavior.

## Rust design

Port as a two-variant enum with `FromStr` returning a typed error. Serialize as uppercase `SIM`/`FID` and parse case-insensitively, because the wire string comparison is the behavior. The compact JSON encoding lives in `SsrcGroup`, not here.

## Performance opportunities

none applies. A two-value enum parse runs at signaling rate (docs/10-performance-playbook.md#5).

## Tests and fixtures

No standalone test file exists for the enum itself, but `SsrcGroupTest.kt` exercises `SsrcGroupSemantics.fromString`/`toString` directly in its first context; `EndpointSourceSetTest.kt` covers group parsing with both semantics through `SsrcGroup`. Reuse the `source-signaling/` fixture: one `ssrc-group` with semantics `SIM` and one with `FID`, plus one invalid-semantics group with its error.

## Open questions

none.
