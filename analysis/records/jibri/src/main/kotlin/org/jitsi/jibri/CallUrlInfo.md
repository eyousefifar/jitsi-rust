---
id: jibri:src/main/kotlin/org/jitsi/jibri/CallUrlInfo.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/CallUrlInfo.kt
lang: kt
loc: 63
kind: source
priority: 1
target: recorder
subsystem: recorder.api
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 1
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/CallUrlInfoTest.kt"]
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/XmppUtils.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt]]"
---
## Purpose

`CallUrlInfo` models the URL the recorder's browser joins: a `baseUrl`, a `callName`, a `tenant`, and optional `urlParams` appended after a `#` joined by `&` (jibri:src/main/kotlin/org/jitsi/jibri/CallUrlInfo.kt:24-34).

## In the system

`getCallUrlInfoFromJid` constructs it from the start request's room JID (jibri:src/main/kotlin/org/jitsi/jibri/util/XmppUtils.kt:28-63). `XmppApi` puts it into `CallParams` (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:420-433). `JibriSelenium` and the page objects read `callUrl` to drive the browser (jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt; selenium/pageobjects/AppCallPage.kt).

## Behavior notes

1. `callUrl` is `baseUrl + "/" + callName`, plus `"#" + urlParams.join("&")` when params exist (jibri:src/main/kotlin/org/jitsi/jibri/CallUrlInfo.kt:36-44).
2. Equality and hashing ignore `urlParams` and lowercase `baseUrl` and `callName` (jibri:src/main/kotlin/org/jitsi/jibri/CallUrlInfo.kt:46-56). The comment calls the param drop purposeful.
3. `equals` is defined as `hashCode() == other.hashCode()` (jibri:src/main/kotlin/org/jitsi/jibri/CallUrlInfo.kt:46-51). This is technically unsound in Java (hash collisions compare equal), but the practical semantics are fact 2: structural equality on lowercased base and call.
4. `withAdditionalUrlParams` appends and deduplicates, preserving first-seen order (jibri:src/main/kotlin/org/jitsi/jibri/CallUrlInfo.kt:58-59).
5. `toString` hides `urlParams` contents (`empty`/`not-empty`) (jibri:src/main/kotlin/org/jitsi/jibri/CallUrlInfo.kt:61-62).

## Rust design

`struct CallUrlInfo { base_url: String, call_name: String, tenant: String, url_params: Vec<String> }` with `impl Display` producing `callUrl` and a hand-written `PartialEq`/`Hash` on `(base_url.to_lowercase(), call_name.to_lowercase())` to match facts 2-3 exactly. `with_additional_url_params` returns a new value with dedup via a seen-set over the vector (order preserved, like Kotlin `distinct()`). The struct is plain data: no async, no locks. `XmppUtils` (separate record) owns the JID-to-URL derivation.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Build `callUrl` into a caller-provided buffer or return `Cow` when there are no params | Avoids re-formatting the URL on every use in the selenium flow | low | Checklist item 2: the URL is formatted repeatedly per session; one owned `String` computed lazily suffices. Not hot; keep simple |

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/CallUrlInfoTest.kt` (jibri:src/test/kotlin/org/jitsi/jibri/CallUrlInfoTest.kt:33-97). It covers `callUrl` with and without params, `withAdditionalUrlParams` dedup, and equality ignoring params and case. No fixtures needed; this is pure logic.

## Open questions

1. No `recorder` requirement registry exists yet (docs 02-07 have no `R-rr-*`). Set `requirements` when it is written. blocked: not answerable from the corpus; needs port-time verification

## 