---
id: jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/HomePage.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/HomePage.kt
lang: kt
loc: 26
kind: source
priority: 1
target: recorder
subsystem: recorder.selenium
status: done
decision: drop
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/AbstractPageObject.kt]]"
---
## Purpose

A page object for the jitsi-meet landing page (domain root, not in a call). The class adds nothing: it inherits only `AbstractPageObject.visit` (jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/HomePage.kt:22-26).

## In the system

Nothing in the jibri main tree constructs it. A repo-wide grep for `HomePage` outside this file returns no main-source usage; it is dead scaffolding kept for potential pre-join flows (for example the historical localStorage-on-landing-page pattern that `config.useHostPageLocalStorage` replaced; see JibriSelenium.kt:390).

## Behavior notes

1. No members beyond the inherited `visit` (jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/HomePage.kt:26). Behavior is exactly AbstractPageObject's: navigate, log duration, return true (AbstractPageObject.kt:32-41).
2. Unused in main sources (grep over `reference/jibri/src/main/kotlin`, verified 2026-10-21). `unverified` only for any usage in tests or scripts outside `src/main`.

## Rust design

Decision: **drop**. No behavior to port beyond what `AbstractPageObject` (also dropped; its navigation log moves into `BrowserSession::navigate`) and no callers. If a future flow needs a landing-page step, add a `navigate` call at that point; a type for it would carry nothing.

## Performance opportunities

None applies. Dead code.

## Tests and fixtures

None. Nothing to port; nothing to fixture.

## Open questions

1. Confirm no test or tooling outside `src/main/kotlin` references `HomePage` before final deletion in the port plan (one grep at M7). blocked: not answerable from the corpus; needs port-time verification

## 