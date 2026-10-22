---
id: jibri:src/test/kotlin/org/jitsi/jibri/util/XmppUtilsTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/util/XmppUtilsTest.kt
lang: kt
loc: 76
kind: test
priority: 2
target: recorder
subsystem: recorder.control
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
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/XmppUtils.kt]]"
---

## Purpose

Table test for `getCallUrlInfoFromJid` (jibri:src/main/kotlin/org/jitsi/jibri/util/XmppUtils.kt:24-33), the room-JID to browser-URL translation applied to every XMPP start request. Six vectors cover the tenant and strip rules.

## In the system

Pure logic test: it builds bare JIDs with `JidCreate.entityBareFrom` and compares whole `CallUrlInfo` values (jibri:src/test/kotlin/org/jitsi/jibri/util/XmppUtilsTest.kt:30-74). Constants: base domain `brian.jitsi.net`, base URL `http://brian.jitsi.net` (XmppUtilsTest.kt:26-27).

## Behavior notes

What the tests prove (each cites XmppUtilsTest.kt):

1. `roomName@brian.jitsi.net`, strip "", baseUrl null -> `CallUrlInfo("https://brian.jitsi.net", "roomName")` (XmppUtilsTest.kt:31-37).
2. baseUrl `http://brian.jitsi.net` set -> used verbatim, no https rewrite (XmppUtilsTest.kt:38-44).
3. baseUrl empty string -> same as null, https default (XmppUtilsTest.kt:45-51).
4. `roomName@mucdomain.brian.jitsi.net`, strip `mucdomain.` -> `https://brian.jitsi.net`, no tenant (XmppUtilsTest.kt:52-58).
5. `roomName@mucdomain.subdomain.brian.jitsi.net`, strip `mucdomain.` -> `https://brian.jitsi.net/subdomain` with tenant `subdomain` (XmppUtilsTest.kt:59-63).
6. `roomName@conference.conference.brian.jitsi.net`, strip `conference`, base domain `conference.brian.jitsi.net` -> only the FIRST `conference` is stripped; URL stays `https://conference.brian.jitsi.net` (XmppUtilsTest.kt:64-73). This pins first-occurrence semantics of the strip (source record fact 5).

Vector extracts worth porting: the six (jid, stripFromRoomDomain, xmppDomain, baseUrl) -> CallUrlInfo rows above, verbatim.

## Rust design

Port to `crates/recorder` as a table-driven unit test over the pure function designed in [jibri:src/main/kotlin/org/jitsi/jibri/util/XmppUtils.kt]. The port parses the JID as a string split on `@`, so the test rows carry plain strings instead of JID objects. Add the not-containing-domain error case from the source record's open item.

## Performance opportunities

none applies. Test-only file; no data path.

## Tests and fixtures

`tests_to_port` is empty because this file is the test; decision: port means porting this file. Rust test target: `crates/recorder::util::xmpp_utils` unit tests. No fixtures.

## Open questions

none.
