---
id: jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/ExternalJWTAuthority.java
repo: jicofo
path: jicofo/src/main/java/org/jitsi/jicofo/auth/ExternalJWTAuthority.java
lang: java
loc: 72
kind: source
priority: 1
target: focus
subsystem: control.auth
status: done
decision: port
risk: low
requirements: [R-fc-003]
touchpoints: ["<conference> (http://jitsi.org/protocol/focus)", "login-url family"]
rust_crates: [tokio, jsonwebtoken]
perf_items: 0
tests_to_port: []
fixtures_needed: ["focus-iq/"]
links:
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AuthenticationAuthority.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/XMPPDomainAuthAuthority.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/auth/AuthConfig.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt]]"
---
## Purpose

The JWT flavor of `XMPPDomainAuthAuthority`. Prosody holds a shared secret and already verified the token; the focus only trusts the sender's domain. The token itself arrives through the `token` attribute of the conference IQ and is parsed without validation elsewhere (see the [jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt] record). This file only changes the session policy.

## In the system

Constructed only by `JicofoServices.createAuthenticationAuthority` when `AuthConfig.type == JWT`, with the `EXT_JWT:`-stripped domain (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt:192-196; AuthConfig.kt:57-66, 88-92). Session handling is entirely inherited from `XMPPDomainAuthAuthority` / `AbstractAuthAuthority`.

## Behavior notes

1. Constructor disables auto login and caps the session lifetime at one minute. The class comment states the intent: sessions live only for the conference and the one minute window covers "on the fly" role upgrade from the anonymous domain (jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/ExternalJWTAuthority.java:47-55).
2. `createLoginUrl` returns null; the login URL is configured or generated in the client, so the `login-url` IQ result carries no URL (lines 58-65). Clients treat a null/absent url as "external flow".
3. `isExternal` returns true (lines 67-71). `createLogoutUrl` stays null from the base class (XMPPDomainAuthAuthority.java:123-126).
4. Consequence of fact 1: every conference IQ for a JWT deployment creates or refreshes a session that expires after 60 idle seconds via the inherited 10-second sweep (AbstractAuthAuthority.java:487-491, 508-530).

## Rust design

Reuse the `AuthAuthority` enum from the [jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/XMPPDomainAuthAuthority.java] record. The `ExternalJwt` variant differs only in: session lifetime constant `Duration::from_secs(60)`, `auto_login: false`, `create_login_url() -> None`, `is_external: true`. No JWT decoding happens here; do not add a `jsonwebtoken` dependency to this module (kept out of `rust_crates`; token claims live in the conference-IQ path). Config comes from [jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/auth/AuthConfig.kt].

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies beyond the session index already accepted in the XMPPDomainAuthAuthority record | - | - | This file adds no code on any request path; only constants. JWT deployments create one short-lived session per join, so the O(1) session index matters even more here. |

## Tests and fixtures

No dedicated upstream test; `XMPPDomainAuthAuthorityTest.kt` exercises the inherited machinery and `AuthConfigTest.kt` covers type detection (`EXT_JWT:` prefix). Fixture: `focus-iq/` conference IQ with `token` attribute on a `EXT_JWT` deployment, result carrying `session-id`.

## Open questions

1. Whether the one-minute lifetime is client-observable in any error case (a session that lapses mid-popup yields `session-invalid`). Resolve by replaying the lib-jitsi-meet moderator.js login flow in a fixture; currently unverified. blocked: needs a replay of the lib-jitsi-meet moderator.js login flow (fixture)
