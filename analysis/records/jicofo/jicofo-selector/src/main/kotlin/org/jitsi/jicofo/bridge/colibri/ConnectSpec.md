---
id: jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ConnectSpec.kt
repo: jicofo
path: jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ConnectSpec.kt
lang: kt
loc: 69
kind: source
priority: 0
target: focus
subsystem: control.colibri2
status: done
decision: port
risk: low
requirements: [R-fc-005]
touchpoints: ["connect@jitsi:colibri2"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port:
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTranscriptionTest.kt"
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTranslationTest.kt"
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTextTranslationTest.kt"
fixtures_needed: ["colibri2/connect"]
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/Connect.kt]]"
  - "[[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ConnectSpecTest.kt]]"
  - "[[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/PerSourceTranslatorSpecsTest.kt]]"
---
## Purpose

`ConnectSpec` is the jicofo-side desired state for one colibri2 `<connect>` (transcriber or translator) on one bridge. It converts to the wire `Connect` element with delta markers, and `sameAs` decides whether a connect changed. The session class and its delta protocol are covered by [[jicofo:.../Colibri2Session.kt]].

## In the system

Constructed only by `ColibriV2SessionManager`: `perSourceTranslatorSpecs` (ids `translator-<sourceName>-<index>`), `buildSingleBridgeTranslatorSpec`, and `buildTranscriberSpec` (jicofo:.../ColibriV2SessionManager.kt:83-99, 457-465, 496-524). Consumed by `Colibri2Session.setConnects`, which signals create/expire/update deltas keyed by `id` (Colibri2Session.kt:312-344). Wire shape: `<connect>` in namespace `jitsi:colibri2` (docs/04-protocol-reference.md section 4, row `<connect>` / `<connects>`).

## Behavior notes

1. Identity is `id`; a session keys its connects by it. The spec is desired state, separate from the wire `Connect` that also carries create/expire delta markers (jicofo:.../ConnectSpec.kt:24-27).
2. Fields: `id`, resolved `url`, `type`, `audio` (default true), `exports` (source names sent to the peer), `requests` (source names received from the peer), `httpHeaders`, and an optional `Ping(interval, timeout)` (jicofo:.../ConnectSpec.kt:28-40).
3. `toConnect` builds the wire element with `protocol = MEDIAJSON` and the given `create`/`expire` markers; headers, exports, requests, and ping are written only when non-empty (jicofo:.../ConnectSpec.kt:43-56).
4. `sameAs` compares url, type, audio, httpHeaders, and ping by equality, and `exports`/`requests` as sets, because source-name order is not significant (jicofo:.../ConnectSpec.kt:58-68). The manager relies on this to avoid re-signaling unchanged connects (jicofo:.../ColibriV2SessionManager.kt:372-383 sorts text-translation languages for the same reason).
5. All three production construction sites are in the manager (`perSourceTranslatorSpecs`, `buildSingleBridgeTranslatorSpec`, `buildTranscriberSpec`); none passes `audio`, so every production connect keeps the default `audio=true` (jicofo:.../ColibriV2SessionManager.kt:90, 457, 506; jicofo:.../ConnectSpec.kt:32).

## Rust design

A plain `ConnectSpec` struct in `crates/focus` with `exports`/`requests` as `BTreeSet<String>` (set equality by construction) and `ping: Option<Ping>`. A `to_connect(create, expire) -> protocol::colibri2::Connect` builder renders the wire element via `crates/protocol` types. Set-typed fields make `same_as` a derived `PartialEq` except `url`/`type`/`audio`/`headers`/`ping`, which compare directly. No behavior change; `Ping` keeps millisecond integers.

## Performance opportunities

None applies. This is a value type built only when the connect set changes, not per message on the join path (docs/10 section 5 item 6). The serialization cost of `toConnect` sits on the per-conference signaling path and is negligible.

## Tests and fixtures

No dedicated upstream test targets this file directly; its behavior is asserted by the transcription and translation suites listed in `tests_to_port` (connect XML and delta assertions). Fixture: one `colibri2/connect` create element with headers, exports, requests, and ping, captured from those tests.

## Open questions

none
