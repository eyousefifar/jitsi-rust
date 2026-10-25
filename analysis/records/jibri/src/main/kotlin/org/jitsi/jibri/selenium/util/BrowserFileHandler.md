---
id: jibri:src/main/kotlin/org/jitsi/jibri/selenium/util/BrowserFileHandler.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/selenium/util/BrowserFileHandler.kt
lang: kt
loc: 21
kind: source
priority: 1
target: recorder
subsystem: recorder.selenium
status: done
decision: replace
risk: low
requirements: []
touchpoints: []
rust_crates: [tracing, tracing-appender]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/util/PjsuaFileHandler.kt]]"
---
## Purpose

An empty subclass of `java.util.logging.FileHandler` (jibri:.../selenium/util/BrowserFileHandler.kt:21). It exists only as a named type for the handler which writes the "browser" logger's output (chromedriver output) to a file.

## In the system

One use: the `JibriSelenium` companion creates `getLoggerWithHandler("browser", BrowserFileHandler())` (jibri:.../selenium/JibriSelenium.kt:446). The no-arg `FileHandler()` constructor takes its output file pattern from the JVM `java.util.logging` configuration, not from this class; that configuration lives outside this repository (unverified).

## Behavior notes

1. The class adds no behavior at all. All behavior is inherited `java.util.logging.FileHandler` (BrowserFileHandler.kt:21).
2. The destination and rotation policy come from the JVM logging config (unverified; resolve by checking the jibri Docker/logback setup).

## Rust design

Decision: replace, because `java.util.logging` does not exist in Rust and the port owns chromedriver directly. The Rust chromedriver wrapper captures the child process's stderr/stdout and writes it with a `tracing` non-blocking file appender (tracing-appender) under a `browser` target. Log rotation is a deployment concern (logrotate), so the port does not reimplement `FileHandler` rotation. No upstream behavior is wire-visible; this change is safe.

## Performance opportunities

None applies. It is a log sink, off every hot path.

## Tests and fixtures

No upstream test exists for this file (`tests_to_port` is empty for that reason). The Rust acceptance check is that chromedriver output lands in the browser log file during the Selenium integration test; no dedicated fixture.

## Open questions

1. Which file pattern and rotation the upstream deployment configures for the browser log. Resolve by reading the jibri Docker image and logback files; it does not block the port. blocked: reading the jibri docker image and logback files; it does not block the port — not answerable statically in this pass

## 