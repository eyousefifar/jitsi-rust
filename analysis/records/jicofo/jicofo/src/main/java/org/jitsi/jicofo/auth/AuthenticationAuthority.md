---
id: jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AuthenticationAuthority.java
repo: jicofo
path: jicofo/src/main/java/org/jitsi/jicofo/auth/AuthenticationAuthority.java
lang: java
loc: 119
kind: source
priority: 1
target: focus
subsystem: focus.auth
status: done
decision: port
risk: low
requirements: [R-fc-003, R-xs-002]
touchpoints: ["conference IQ (http://jitsi.org/protocol/focus)", "login-url IQ", "logout IQ"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["focus-iq/"]
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManager.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AbstractAuthAuthority.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/XMPPDomainAuthAuthority.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/ExternalJWTAuthority.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/AuthenticationIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt]]"
---

## Purpose

The authentication-strategy interface of the focus (R-fc-003): create a login URL, authenticate `conference` IQs, process `logout` IQs, expose session lookups by JID, and report whether the method is external (jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AuthenticationAuthority.java:30-118).

## In the system

Implemented by `AbstractAuthAuthority` (shared engine) with two concrete strategies: `XMPPDomainAuthAuthority` (`isExternal() == false`) and `ExternalJWTAuthority` (AuthenticationAuthority.java:111-114). `JicofoServices` picks one from `AuthConfig.Type` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt:185-191). Consumers: `ConferenceIqHandler` (processAuthentication, getUserIdentity, isExternal property at jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt:116, 256-273) and `AuthenticationIqHandler` (createLoginUrl, processLogoutIq at jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/AuthenticationIqHandler.kt:48, 53).

## Behavior notes

1. `createLoginUrl(machineUID, peerFullJid, roomName, popup)` returns the URL the user must visit; `popup` marks live re-authentication during a running conference (AuthenticationAuthority.java:48-50).
2. `processAuthentication(query, response)` verifies the session and may fill `identity`/`session-id` in the response; a non-null return value is the error IQ to send instead (AuthenticationAuthority.java:64; contract documented at 52-63).
3. `processLogoutIq` destroys the session described by the request and returns the error IQ on refusal (AuthenticationAuthority.java:78).
4. `getSessionForJid` / `getUserIdentity` answer "is this real JID authenticated, and as whom" (AuthenticationAuthority.java:99-108).
5. `isExternal` distinguishes URL-visit flows (external) from XMPP-domain login flows (AuthenticationAuthority.java:111-114).
6. `start`/`shutdown` bracket the lifetime (AuthenticationAuthority.java:116-118); expiry polling lives in the abstract class.

## Rust design

Port as a Rust trait with the same seven operations; the two implementations become `XmppDomainAuthority` and `ExternalJwtAuthority` behind `enum Box<dyn AuthenticationAuthority>` chosen at startup from `AuthConfig` (R-fc-003). Error returns use the focus IQ error enum shared with `crates/protocol`. No behavioral additions; the trait is a 1:1 shape.

## Performance opportunities

none applies — an interface with no code on any data path (docs/10-performance-playbook.md#5 items 1-6: no allocation, copies, locks, or syscalls of its own).

## Tests and fixtures

Interface only. Behavior tests exist for the concrete authorities (`XMPPDomainAuthAuthorityTest.kt`, cited in the AbstractAuthAuthority record). Fixture set `focus-iq/` covers the IQ shapes of facts 1-4.

## Open questions

none
