---
id: jibri:src/test/kotlin/org/jitsi/jibri/api/xmpp/XmppApiTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/api/xmpp/XmppApiTest.kt
lang: kt
loc: 290
kind: test
priority: 2
target: recorder
subsystem: recorder.tests
status: done
decision: port
risk: low
requirements: [R-fc-006, R-fc-009]
touchpoints: ["jibri@http://jitsi.org/protocol/jibri"]
rust_crates: [tokio, quick-xml, serde_json]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jibri/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriIqHelper.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriStatusExts.kt]]"
---

## Purpose

Drives `XmppApi.handleIq` against a mocked `MucClient` to pin the jicofo-facing IQ contract: pending-then-on flows, busy errors, app-data parsing, and the bad-request fallback for old jicofo.

## In the system

Acceptance check of the `XmppApi` port and the two iq-helper records. Uses a full `XmppEnvironmentConfig` literal as its config fixture (jibri:src/test/kotlin/org/jitsi/jibri/api/xmpp/XmppApiTest.kt:84-113) and swaps the IO pool for an in-place executor (jibri:src/test/kotlin/org/jitsi/jibri/api/xmpp/XmppApiTest.kt:120-126).

## Behavior notes

1. `start` registers the IQ listener and creates one MUC client per host; the `host:6222` suffix carries an explicit port while the plain host defaults to 5222 (jibri:src/test/kotlin/org/jitsi/jibri/api/xmpp/XmppApiTest.kt:134-141).
2. START file when idle answers PENDING; firing the captured status handler with `Running` sends exactly one follow-up JibriIq with status ON; a later STOP answers OFF and calls `stopService` (jibri:src/test/kotlin/org/jitsi/jibri/api/xmpp/XmppApiTest.kt:143-178).
3. A busy start answers OFF with `failureReason = BUSY` and `shouldRetry = true` (jibri:src/test/kotlin/org/jitsi/jibri/api/xmpp/XmppApiTest.kt:180-190).
4. `appData` JSON (`file_recording_metadata.upload_credentials{service_name,token}`) is parsed and passed intact to `startFileRecording`; an IQ from an unknown MUC client is answered with error condition `bad-request` (jibri:src/test/kotlin/org/jitsi/jibri/api/xmpp/XmppApiTest.kt:191-218).
5. With `supportsBadRequest`, an invalid stream key answers inline OFF/ERROR/`shouldRetry=false` with the bad-request extension detail; without it, the start IQ answers PENDING and the OFF/ERROR report arrives later on the async path with the extension absent (jibri:src/test/kotlin/org/jitsi/jibri/api/xmpp/XmppApiTest.kt:221-281).

## Rust design

Port as `crates/recorder::api::xmpp::tests`. Replace mockk with a fake `MucClient` that records sent stanzas; parse replies with the `crates/protocol::jibri` model and assert status/failureReason/shouldRetry fields. Fact 5's ordering guard (no stanza before the delayed report) becomes a tokio-time-based assertion: paused clock, send at the 200 ms mark, assert empty before. The config literal of lines 84-113 is the `jibri/` config fixture.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; target `crates/recorder::api::xmpp::tests`. Fixture `jibri/`: the `XmppEnvironmentConfig` literal (two hosts, ports 5222/6222, two MUCs) and the `appData` JSON of fact 4. Both pin the wire/config contract for the whole XMPP api surface.

## Open questions

none
