---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/auth/AuthConfigTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/auth/AuthConfigTest.kt
lang: kt
loc: 86
kind: test
priority: 2
target: focus
subsystem: focus.config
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
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/auth/AuthConfig.kt]]"

---
## Purpose

Config spec for `jicofo.authentication.*`.

## In the system

Acceptance check for [[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/auth/AuthConfig.kt]].

## Behavior notes

1. Defaults: auto-login on, type NONE, lifetime 24h, loginUrl unset throws (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/auth/AuthConfigTest.kt:30-37).
2. Legacy `org.jitsi.jicofo.auth.URL=XMPP:<domain>` selects type XMPP and sets the login URL; DISABLE_AUTOLOGIN and AUTH_LIFETIME apply (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/auth/AuthConfigTest.kt:38-53).
3. New config selects type JWT and lifetime; `enabled = false` forces type NONE (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/auth/AuthConfigTest.kt:54-84).

## Rust design

Port into `crates/focus` auth config: enum `Type { none, xmpp, jwt }` with the XMPP login-URL prefix parse. HOCON keys only; legacy properties optional.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
