---
id: jibri:src/test/kotlin/org/jitsi/jibri/selenium/pageobjects/ExternalAPIPageTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/selenium/pageobjects/ExternalAPIPageTest.kt
lang: kt
loc: 126
kind: test
priority: 2
target: recorder
subsystem: recorder.tests
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [serde_json]
perf_items: 0
tests_to_port: []
fixtures_needed: ["recorder/recorder-page/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/ExternalAPIPage.kt]]"
---

## Purpose

Pins `ExternalAPIPage` against a mocked WebDriver: the visit/join result, room and tenant extraction from the call URL, apiError short-circuiting, and the participant-count scripts.

## In the system

Acceptance check of the `ExternalAPIPage` port. Mocks `RemoteWebDriver` and captures the URL passed to `driver.get`; the mocked `executeScript` strings are the literal page-state contract (jibri:src/test/kotlin/org/jitsi/jibri/selenium/pageobjects/ExternalAPIPageTest.kt:21-53).

## Behavior notes

1. `visit` returns true exactly when `window.jibriPageState?.conferenceJoined === true` after loading the page, and false otherwise (jibri:src/test/kotlin/org/jitsi/jibri/selenium/pageobjects/ExternalAPIPageTest.kt:25-39).
2. Room/tenant table: `roomname` -> room `roomname`, tenant `""`; `tenant/roomname` -> `roomname`/`tenant`; `tenant/abc/roomname` -> `roomname`/`abc`; `org/tenant/abc/test` -> `test`/`abc` (jibri:src/test/kotlin/org/jitsi/jibri/selenium/pageobjects/ExternalAPIPageTest.kt:41-61).
3. When the explicit tenant is empty, the tenant comes from the baseUrl path (`https://meet.example.com/tenant-test` -> `tenant=tenant-test`) — the HTTP API case (jibri:src/test/kotlin/org/jitsi/jibri/selenium/pageobjects/ExternalAPIPageTest.kt:63-74).
4. An `apiError` at any poll (first or later) stops visiting and returns false, with no further polls; the participant scripts return the raw count, `isCallEmpty` is true only for count 1, and a failing jigasi script yields 0 (jibri:src/test/kotlin/org/jitsi/jibri/selenium/pageobjects/ExternalAPIPageTest.kt:76-124).

## Rust design

Port as `crates/recorder::selenium::page_objects::external_api_page::tests`. The WebDriver mock becomes a fake CDP connection returning canned `Runtime.evaluate` values; assert on the loaded URL string (the `room=`/`tenant=` query) per the source record's CDP adapt decision. The page-state script literals — `return window.jibriPageState?.apiError;` and `return window.jibriPageState?.conferenceJoined === true;` — must stay byte-identical: they are the contract with the bundled `recorder.html`.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; target `crates/recorder::selenium::page_objects::external_api_page::tests`. Fixture `recorder/recorder-page/`: the four room/tenant URL rows and the two script literals; the apiError table (`errorAtCall` 1 vs 4) drives the short-circuit test.

## Open questions

none
