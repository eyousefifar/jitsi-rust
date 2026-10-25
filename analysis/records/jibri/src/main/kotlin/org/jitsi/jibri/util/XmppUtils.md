---
id: jibri:src/main/kotlin/org/jitsi/jibri/util/XmppUtils.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/util/XmppUtils.kt
lang: kt
loc: 65
kind: source
priority: 1
target: recorder
subsystem: recorder.control
status: done
decision: port
risk: medium
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/util/XmppUtilsTest.kt"]
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/CallUrlInfo.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt]]"
---
## Purpose

`getCallUrlInfoFromJid` translates the room JID of a start `JibriIq` into the `CallUrlInfo` the browser will join: base URL, call name, and tenant (jibri:src/main/kotlin/org/jitsi/jibri/util/XmppUtils.kt:24-33).

## In the system

`XmppApi.handleStartService` calls it for every XMPP start request, with the environment's `stripFromRoomDomain`, `xmppDomain`, and `baseUrl` (XmppApi.kt:420-426). The result rides in `CallParams` into `JibriManager` and the selenium flow ([jibri:src/main/kotlin/org/jitsi/jibri/CallUrlInfo.kt]). HTTP start requests carry the URL directly and skip this file.

## Behavior notes

1. Pipeline: take the room JID's domain (line 36); remove the `stripFromRoomDomain` prefix once, case-insensitively (line 39); the tenant subdomain is whatever remains before the first case-insensitive occurrence of `xmppDomain`, trimmed of surrounding dots (line 42); the call name is the JID localpart (line 44).
2. `baseCallUrl` is `https://<xmppDomain>` when `baseUrl` is null or empty; otherwise `baseUrl` verbatim (lines 48-51).
3. Empty subdomain yields `CallUrlInfo(baseCallUrl, callName, "")`; otherwise the base becomes `<baseCallUrl>/<subdomain>` and the tenant is the subdomain (lines 53-56).
4. Any exception inside the pipeline is rethrown as `CallUrlInfoFromJidException` with all inputs echoed (lines 57-62). Notably, a domain that does not contain `xmppDomain` makes `indexOf` return -1 and `subSequence(0, -1)` throw, so it surfaces as this exception (lines 42, 57-62).
5. `replaceFirst` removes only the first occurrence (line 39); the `conference.conference.` test pins first-occurrence semantics (XmppUtilsTest.kt:63-73).

## Rust design

A pure function: `fn get_call_url_info_from_jid(room_jid: &str, strip_from_room_domain: &str, xmpp_domain: &str, base_url: Option<&str>) -> Result<CallUrlInfo, CallUrlInfoFromJidException>`. Split the JID on the first `@` for localpart and domain, then mirror the three string steps with case-insensitive find-and-splice helpers. Reproduce fact 4's failure as the same error type; keep the message text for log parity. No async, no I/O. The input here is the already-parsed room JID string from `JibriIq`, so this record owns no XML.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | One short string computation per session start; nothing measurable at 10x (checklist item 5) |

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/util/XmppUtilsTest.kt` (XmppUtilsTest.kt:25-76): no-subdomain default URL, `baseUrl` set, `baseUrl` empty string, stripped MUC domain, call subdomain promoted to tenant, and nested first-occurrence strip. Add the not-containing-domain error case for fact 4. Pure logic; no fixtures.

## Open questions

1. No recorder requirement registry exists yet (docs 02-07 define no `R-rr-*`). Set `requirements` when it is written. blocked: not answerable from the corpus; needs port-time verification

## 