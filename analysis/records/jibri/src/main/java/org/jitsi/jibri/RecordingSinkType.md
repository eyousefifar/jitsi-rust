---
id: jibri:src/main/java/org/jitsi/jibri/RecordingSinkType.java
repo: jibri
path: src/main/java/org/jitsi/jibri/RecordingSinkType.java
lang: java
loc: 47
kind: source
priority: 1
target: recorder
subsystem: recorder.api
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [serde]
perf_items: 1
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/api/http/HttpApiTest.kt"]
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/metrics/JibriMetrics.kt]]"
---
## Purpose

`RecordingSinkType` is the three-value classification of what this jibri instance does: `STREAM`, `FILE`, or `GATEWAY` (jibri:src/main/java/org/jitsi/jibri/RecordingSinkType.java:27-34). The XMPP/HTTP start requests carry it, `JibriManager` selects a service with it, and metrics use it as a tag.

## In the system

`JibriManager` passes it to `throwIfBusy`, the metrics calls, and `startService` (jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt:158-248). `HttpApi` reads it from the JSON body field `sinkType` to pick the service (jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt:70, 205). `JibriMetrics` derives a statsd tag from it (jibri:src/main/kotlin/org/jitsi/jibri/metrics/JibriMetrics.kt:46-66, 184-188). The file exists in Java only because Jackson case-insensitive enum binding did not work from Kotlin (jibri:src/main/java/org/jitsi/jibri/RecordingSinkType.java:24-26).

## Behavior notes

1. Values serialize as lowercase strings `stream`, `file`, `gateway` (jibri:src/main/java/org/jitsi/jibri/RecordingSinkType.java:29-34).
2. `fromString` uppercases the input before `valueOf`, so JSON input is case-insensitive (jibri:src/main/java/org/jitsi/jibri/RecordingSinkType.java:43-46). An unknown value throws `IllegalArgumentException`, which `HttpApi` maps to HTTP 500 (jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt:126-129).
3. The upstream comment flags `GATEWAY` as a design wart: the XMPP protocol never uses this type; `XmppApi` derives a separate `JibriMode` from the IQ instead (jibri:src/main/java/org/jitsi/jibri/RecordingSinkType.java:31-33; jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriIqHelper.kt:55-71).

## Rust design

Plain `enum RecordingSinkType { Stream, File, Gateway }` with `#[serde(rename_all = "lowercase")]`. Add a case-insensitive deserializer (`serde` value uppercase then match) to keep fact 2, and map unknown values to a typed `StartServiceError::InvalidSinkType` so the HTTP layer can answer 400 instead of upstream's 500 (jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt:122-129). Note the safety of the change: upstream's 500 for a bad `sinkType` is an accident of `IllegalArgumentException`, not wire behavior a client depends on; the HTTP status text is the observable contract we keep for valid values.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Parse the enum without allocating an uppercase copy (`eq_ignore_ascii_case`) | Removes one small allocation per request | low | Checklist item 1: one allocation per control message, trivially zero |

## Tests and fixtures

No dedicated upstream test exists. `HttpApiTest` exercises `sinkType` values `FILE` and `STREAM` through the HTTP start flow (jibri:src/test/kotlin/org/jitsi/jibri/api/http/HttpApiTest.kt:142, 171, 205); port those cases inside the HttpApi port. Add a unit case for `gateway` and for case-insensitive input, which upstream leaves uncovered.

## Open questions

1. No `recorder` requirement registry (docs 02-07 define `R-fc-*`, `R-ar-*`, but no `R-rr-*`). Resolve when the recorder requirements are written; then set `requirements` here. blocked: deferred by design — resolve the recorder requirements are written; then set `requirements` here

## 