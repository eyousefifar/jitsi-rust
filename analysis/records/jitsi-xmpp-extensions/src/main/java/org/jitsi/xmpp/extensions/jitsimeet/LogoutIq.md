---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/LogoutIq.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/LogoutIq.java
lang: java
loc: 136
kind: source
priority: 1
target: protocol
subsystem: protocol.focus
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["logout@http://jitsi.org/protocol/focus"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/logout.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/LogoutIqProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/LoginUrlIq.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AbstractAuthAuthority.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/ErrorFactory.java]]"
  - "[[lib-jitsi-meet:modules/xmpp/moderator.js]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/AuthenticationIqHandler.kt]]"
---

## Purpose

The `logout` IQ. A client sends it to the focus to destroy its authentication session; the result may carry a `logout-url` the user must visit to finish external logout (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/LogoutIq.java:24-29). Namespace is the `conference` namespace (LogoutIq.java:41).

## In the system

Stock clients send it: `moderator.js` builds `<logout session-id='...'>` and clears the stored session id on success (lib-jitsi-meet:modules/xmpp/moderator.js:656-688). jicofo registers the provider (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:87), routes `type='set'` to `AbstractAuthAuthority.processLogoutIq`, which answers `session-invalid` (via [[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/ErrorFactory.java]]) for an unknown session, else a result `LogoutIq` with `logoutUrl` and destroys the session (jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AbstractAuthAuthority.java:448-477).

## Behavior notes

1. Attributes: `session-id` (written only when set, LogoutIq.java:94) and `logout-url` (written only when non-empty, :95-106). The element is always empty (:107).
2. Same URL codec as [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/LoginUrlIq.java]]: setter decodes with `URLDecoder`, writer encodes with form-style `URLEncoder` (LogoutIq.java:99-100, 124-135). The `null` setter input stays null (:128-129).
3. The focus-side session contract is unknown-session to error, known-session to destroy-plus-logout-url; this lives in the authority, not the model (AbstractAuthAuthority.java:450-476).

## Rust design

`struct LogoutIq { session_id: Option<String>, logout_url: Option<String> }` in `crates/protocol`, sharing the Java-`URLEncoder`-compatible helper with LoginUrlIq. The `crates/focus` auth session store implements fact 3: unknown id maps to the `session-invalid` error response (R-xs-020 session lifecycle).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: one IQ per logout per user session; no hot path. |

## Tests and fixtures

No upstream test for this class. Fixture `analysis/fixtures/xmpp/logout.xml`: a `set` with `session-id`, a result with `logout-url`, and a `session-invalid` error. Round-trip and handler-contract checks gate the port (R-pr-002).

## Open questions

none.
