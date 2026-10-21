---
id: jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/AbstractPageObject.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/AbstractPageObject.kt
lang: kt
loc: 42
kind: source
priority: 1
target: recorder
subsystem: recorder.selenium
status: done
decision: drop
risk: low
requirements: []
touchpoints: []
rust_crates: [tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/AppCallPage.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/ExternalAPIPage.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/HomePage.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt]]"
---

## Purpose

Base class for all page objects. It holds the `RemoteWebDriver` and offers one shared operation: `visit`, which navigates the driver to a call URL and logs how long the page load took (jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/AbstractPageObject.kt:29-41).

## In the system

`AppCallPage` and `ExternalAPIPage` extend it and both override `visit` (AppCallPage.kt:25-62, ExternalAPIPage.kt:33-81); each override calls `super.visit` (AppCallPage) or replaces navigation entirely (ExternalAPIPage). `HomePage` extends it with no additions. Construction happens via `CallPage.create(driver)` from `JibriSelenium` (jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/CallPage.kt:77-81).

## Behavior notes

1. `visit` returns `true` unconditionally after `driver.get` returns; failure surfaces only as a driver exception, which propagates to the caller (jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/AbstractPageObject.kt:32-41). The caller contract is "no exception means the page loaded".
2. The only logged datum is the load duration (:35-39). It feeds jibri's join-latency diagnostics.
3. `driver.get` blocks until the page load completes or the driver's page-load timeout (60 s, set in JibriSelenium.kt:219) fires.

## Rust design

Decision: **drop** the class. It exists only to share the Selenium driver handle among Kotlin page objects; the Rust port's `BrowserSession` actor (see the JibriSelenium record) owns navigation. Its one behavior — navigate, then log the elapsed time — becomes `BrowserSession::navigate(url)` with a `tracing::info!` of the duration. `AppCallPage::visit` and `ExternalAPIPage::visit` call it (or its `Page.navigate` equivalent) directly. Nothing observable is lost.

## Performance opportunities

None applies. One navigation call per join; no data path.

## Tests and fixtures

No upstream test. No port target remains after the drop; the navigation-duration log line is asserted implicitly by the lifecycle fixture of the JibriSelenium record (`recorder/selenium-lifecycle/`).

## Open questions

none.
