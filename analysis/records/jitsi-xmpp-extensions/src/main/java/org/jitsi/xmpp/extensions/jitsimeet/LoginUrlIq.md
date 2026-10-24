---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/LoginUrlIq.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/LoginUrlIq.java
lang: java
loc: 205
kind: source
priority: 1
target: protocol
subsystem: protocol.focus
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["login-url@http://jitsi.org/protocol/focus"]
rust_crates: [quick-xml]
perf_items: 1
tests_to_port: ["jitsi-xmpp-extensions/src/test/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIqProviderTest.java"]
fixtures_needed: ["xmpp/login-url.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/LoginUrlIqProvider.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/AuthenticationIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AbstractAuthAuthority.java]]"
  - "[[lib-jitsi-meet:modules/xmpp/moderator.js]]"
---
## Purpose

The `login-url` IQ of the external-authentication flow. A client asks the focus for the URL of the external login system; the focus answers with a `login-url` result carrying the URL (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/LoginUrlIq.java:25-30). The element shares the `conference` namespace `http://jitsi.org/protocol/focus` (LoginUrlIq.java:34).

## In the system

jicofo registers the provider at startup (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:86) and handles `type='get'` requests synchronously in [jicofo:.../AuthenticationIqHandler.kt]: it requires `room` (not_acceptable error when absent), requires a non-blank `machine-uid` (bad_request otherwise), then returns a result `LoginUrlIq` whose `url` comes from `authAuthority.createLoginUrl` (AuthenticationIqHandler.kt:35-51). The handler substitutes the original sender JID when a client proxy sits in front (AuthenticationIqHandler.kt:62-67). The client half in this checkout is absent: `moderator.js` implements authentication through the `conference` IQ instead (lib-jitsi-meet:modules/xmpp/moderator.js:616-650), and no `login-url` sender exists in lib-jitsi-meet, jitsi-meet, or Lobby.js. The sibling session-destroy flow is [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/LogoutIq.java]].

## Behavior notes

1. Attributes: `url`, `room` (EntityBareJid), `machine-uid`, `popup` (nullable Boolean). `url`, `room`, and `machine-uid` are written only when set; `popup` only when non-null (LoginUrlIq.java:96-120).
2. The element is always empty (`setEmptyElement`, LoginUrlIq.java:122). No children exist.
3. URL codec asymmetry: the setter URL-decodes (`URLDecoder.decode`, LoginUrlIq.java:138-148), so the stored value is decoded; serialization re-encodes with `URLEncoder.encode` (LoginUrlIq.java:96-108). `URLEncoder` is form encoding (space becomes `+`), so the Rust encoder must match Java semantics, not plain percent-encoding, or stock round trips break. The upstream test pins the round trip (jitsi-xmpp-extensions/src/test/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIqProviderTest.java:105-141, 173-197).
4. Focus-side error contract: missing `room` gives `not-acceptable`; blank `machine-uid` gives `bad-request` with the text "missing mandatory attribute 'machineUID'" (AuthenticationIqHandler.kt:37-42).
5. The provider parses `popup` with `Boolean.parseBoolean`, so any non-"true" text reads as false (LoginUrlIqProvider.java:82-88).

## Rust design

`struct LoginUrlIq { url: Option<String>, room: Option<Jid>, machine_uid: Option<String>, popup: Option<bool> }` in `crates/protocol`; the generic IQ envelope stays in the shared stanza layer (same split as [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIq.java]]).

- Keep the decoded-in-memory, encoded-on-write rule (fact 3). Implement a Java-`URLEncoder`-compatible encoder in one shared helper; `LoginUrlIq` and `LogoutIq` use it.
- `room` validates as a bare JID at parse time; a failure maps to the provider's null-and-drop behavior (R-pr-002).
- The handler port lives in `crates/focus`: validate per fact 4, answer sync (no async latency), and reuse the client-proxy JID rewrite rule (AuthenticationIqHandler.kt:62-67).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| None beyond one-pass serialization: encode the URL while writing attributes instead of building the child string twice (upstream builds the IQ, then `toXML` serializes it again, LoginUrlIq.java:92-124) | One string pass per auth IQ | low | Checklist items 1-2: one IQ per authentication, not per packet; the win is code simplicity, not throughput. |

Checklist items 3-5: no locks, no syscalls, no 10x concern. One login per user session.

## Tests and fixtures

Port `testParseLoginUrlIq` and `testLoginUrlIqToXml` from ConferenceIqProviderTest.java:105-141, 173-197; they pin the URL codec (fact 3) and the empty-element shape (fact 2). Add fixture `analysis/fixtures/xmpp/login-url.xml`: one `get` with `room` + `machine-uid`, one `result` with an encoded `url`, and one missing-`room` error IQ. Needed before the port passes (R-pr-002).

## Open questions

1. No stock client in this checkout sends `login-url`; jicofo still serves it. Confirm whether current jitsi-meet releases dropped the flow (git history) before deciding `crates/focus` ships the handler as active or legacy-compatible. resolved: no login-url usage exists in the current lib-jitsi-meet tree (grep = 0 hits); ship the focus handler as legacy-compatible
2. Does any client depend on `popup` being echoed as `popup='true'`/`'false'` versus omitted when the request omitted it? The echo follows fact 1's optional write; resolve with a wire capture of a real authentication. blocked: needs a wire capture of a real authentication to decide the popup echo
