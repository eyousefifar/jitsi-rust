---
id: jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriIqHelper.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriIqHelper.kt
lang: kt
loc: 71
kind: source
priority: 1
target: recorder
subsystem: recorder.api
status: done
decision: port
risk: low
requirements: [R-fc-009]
touchpoints: ["jibri@http://jitsi.org/protocol/jibri"]
rust_crates: []
perf_items: 1
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/api/xmpp/XmppApiTest.kt"]
fixtures_needed: ["jibri/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIq.java]]"
---

## Purpose

`JibriIqHelper` plus its extension functions build result IQs for a received `JibriIq` and classify a start request into a `JibriMode` (file, stream, sipgw, undefined) (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriIqHelper.kt:26-71).

## In the system

`XmppApi` is the only user: `createResult` for IQ responses (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:291-351, 404-406), `JibriIqHelper.create` for the asynchronous ON/OFF follow-up IQs (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:354-395), and `mode()` for start dispatch (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:436). The upstream TODO says this belongs in `JibriIq` itself (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriIqHelper.kt:24).

## Behavior notes

1. `JibriIqHelper.create(from, ...)` builds a new `JibriIq` of type `set` (default) addressed `to = from`, for the out-of-band status IQs that are not responses (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriIqHelper.kt:31-39).
2. `createResult` swaps `to`/`from` from the request, copies `stanzaId` and `sipAddress`, and sets type `result`; the block then sets status/failure fields (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriIqHelper.kt:46-53).
3. `mode()`: a non-blank `sipaddress` attribute makes the request `SIPGW`, overriding any `recording_mode` (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriIqHelper.kt:62-65). Otherwise FILE/STREAM from `recording_mode`, else UNDEFINED (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriIqHelper.kt:66-70).
4. `JibriMode.SIPGW` carries the literal `sipgw` (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriIqHelper.kt:58).
5. Wire shape: element `jibri`, namespace `http://jitsi.org/protocol/jibri`; attributes include `action`, `status`, `recording_mode`, `sipaddress` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIq.java:61-66, 49-137).

## Rust design

No separate type. Put `fn result_for(request: &JibriIq) -> JibriIq` and `fn mode(iq: &JibriIq) -> JibriMode` on the `crates/protocol` jibri module (docs/07 section 3: stanza models live in `protocol`). `JibriMode` is a four-value enum. The functions are pure; the port is a direct translation of facts 1-3.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| None applies | - | - | Two pure functions over one IQ per request; no allocation, copy, lock, or syscall dimension (docs/10#5 items 1-6) |

## Tests and fixtures

`XmppApiTest` covers result construction and mode dispatch through the API (jibri:src/test/kotlin/org/jitsi/jibri/api/xmpp/XmppApiTest.kt). Fixture `jibri/`: one start IQ with `sipaddress`, one with `recording_mode=file`, one with `recording_mode=stream`, one without either mode attribute; these also feed the XmppApi record.

## Open questions

none.
