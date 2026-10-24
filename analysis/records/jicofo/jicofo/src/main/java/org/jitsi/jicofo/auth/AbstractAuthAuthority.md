---
id: jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AbstractAuthAuthority.java
repo: jicofo
path: jicofo/src/main/java/org/jitsi/jicofo/auth/AbstractAuthAuthority.java
lang: java
loc: 531
kind: source
priority: 1
target: focus
subsystem: focus.auth
status: done
decision: port
risk: medium
requirements: [R-fc-003, R-xs-002]
touchpoints: ["conference IQ (http://jitsi.org/protocol/focus)", "login-url IQ", "logout IQ", "session-invalid error extension", "session-id/identity attributes"]
rust_crates: [tokio, tracing]
perf_items: 2
tests_to_port:
  - "jicofo/src/test/kotlin/org/jitsi/jicofo/auth/XMPPDomainAuthAuthorityTest.kt"
fixtures_needed: ["focus-iq/"]
links:
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AuthenticationAuthority.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AuthenticationSession.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AuthenticationListener.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/XMPPDomainAuthAuthority.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/ExternalJWTAuthority.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/ErrorFactory.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/AuthenticationIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManager.kt]]"
  - "[[lib-jitsi-meet:modules/xmpp/moderator.js]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIq.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt]]"
---
## Purpose

Shared engine for the two `AuthenticationAuthority` implementations (`XMPPDomainAuthAuthority`, `ExternalJWTAuthority`). It owns the session store (keyed by session id), the login/logout IQ flow, session verification for `conference` IQs, expiry, and listener notification (jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AbstractAuthAuthority.java:40-42). Full flow walk: [AbstractAuthAuthority-notes.md](AbstractAuthAuthority-notes.md).

## In the system

`JicofoServices` builds it from `AuthConfig` (`XMPP` -> `XMPPDomainAuthAuthority`, external JWT otherwise) and starts it (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt:64, 185-191). `ConferenceIqHandler.processExtensions` calls `processAuthentication` and rejects new-room creation for identities the authority does not know (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt:244-275). `AuthenticationIqHandler` routes `login-url` and `logout` IQs to it (jicofo:.../AuthenticationIqHandler.kt:35-53). `AuthenticationRoleManager` registers a listener and polls `getSessionForJid` to grant ownership (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManager.kt:120-166). The class also implements `ConferenceStore.Listener` to purge sessions when conferences end (AbstractAuthAuthority.java:41, 284-308).

## Behavior notes

1. Config: `enableAutoLogin` (destroy sessions at conference end when false) and `authenticationLifetime` (jicofo:.../AbstractAuthAuthority.java:102-113).
2. The store is a `ConcurrentHashMap<sessionId, AuthenticationSession>`; nearly all access holds `syncRoot`, but `getSession(String)` does an unlocked `Map#get` — safe only because of the CHM, as the comment explains (74-86, 234-237).
3. Lookup helpers `findSession`/`findSessionForIdentity`/`findSessionForJabberId` copy all values and linear-scan (122-132, 194-225). `getSessionForJid`/`getUserIdentity` therefore cost O(sessions) per call (243-258).
4. `createNewSession` generates a collision-free UUID under `syncRoot` and stores by session id (144-179).
5. `processAuthentication` wraps the abstract `processAuthLocked` in `syncRoot` — the whole authentication decision is serialized (350-366).
6. `verifySession` (381-405): blank session id passes; unknown id returns `not-acceptable` with the application-specific `session-invalid` extension (ErrorFactory.createSessionInvalidResponse, jicofo:.../ErrorFactory.java:50-66); a session whose `machineUID` differs from the query's returns `not-acceptable` "machine UID mismatch or empty".
7. `authenticateJidWithSession` binds the peer JID to the session, notifies listeners (`jidAuthenticated`), refreshes the activity timestamp, and fills the response with `identity` and `session-id` (424-441). Wire: `ConferenceIq` attributes `session-id`/`identity` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIq.java:67, 76-78).
8. `processLogoutIq` (446-473): unknown session -> session-invalid error; otherwise returns a result `LogoutIq` carrying `createLogoutUrl(sessionId)` and destroys the session.
9. Expiry: a daemon `Timer` polls every 10 s and removes sessions idle longer than `authenticationLifetime` (51, 487-503, 508-530).
10. `conferenceEnded` removes all sessions bound to that room, only when auto login is disabled (284-308).
11. Subclass contracts: `processAuthLocked` (the actual auth decision), `createLoginUrl`, `createLogoutUrl`, `isExternal`. `XMPPDomainAuthAuthority` is non-external, logs in via the room URL `./<room>?login=true`, and creates a session from `machineUID` + bare JID (jicofo:.../XMPPDomainAuthAuthority.java:90-126).
12. Client contract: after visiting the login URL, the client re-sends the `conference` IQ and stores the returned `session-id` (lib-jitsi-meet:modules/xmpp/moderator.ts `authenticate()`, cited in the moderator record); the login popup posts the sessionId back to the opener (lib-jitsi-meet:modules/xmpp/moderator.js:112-124).

## Rust design

One `AuthAuthority` trait plus an `AbstractAuthority` core struct in `crates/focus`. State: `sessions: DashMap<String, AuthenticationSession>` plus two derived indexes (`by_jid`, `by_identity_muid`) to remove the linear scans of fact 3 — safe because jid binding is single-writer under the authority lock. `process_authentication` takes `&mut self` through the conference handler task (replaces `syncRoot`). Expiry becomes one `tokio::time::interval` task (10 s) instead of a `java.util.Timer`. Error construction mirrors `ErrorFactory`: `not-authorized`, `not-acceptable` + `session-invalid` extension, `not-acceptable` with text; serialize the `session-invalid` extension with `crates/protocol`. Keep the machine-UID mismatch check byte-exact (fact 6): it is a security control, not an optimization target.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Index sessions by JID (and by identity+MUID) instead of the linear `findSession` scans (fact 3) | `getSessionForJid` goes O(1); it is called per member join by `AuthenticationRoleManager` (ChatRoomRoleManager.kt:140, 159) and per conference IQ by `ConferenceIqHandler` (ConferenceIqHandler.kt:267) | low | Checklist item 1: O(sessions) work per join at 10x scale multiplies into join storms. Wire-invisible. |
| Replace the Timer poll with an interval task and a min-heap (or lazy expiry on access) | Removes the O(sessions) sweep every 10 s under the global lock | low | Checklist item 3: expiry holds `syncRoot` while iterating (508-530), blocking authentication during the sweep. |

No S1-S9 apply: no media or packet path; the cost is per-IQ and per-join.

## Tests and fixtures

Port `jicofo/src/test/kotlin/org/jitsi/jicofo/auth/XMPPDomainAuthAuthorityTest.kt`; it exercises base-class flows (session create/verify/expiry) through the XMPP-domain subclass. Fixtures (`focus-iq/`): a `conference` IQ with/without `session-id`, the `not-acceptable` + `session-invalid` error, the machine-UID mismatch error, a `login-url` IQ/result pair, and a `logout` IQ with a logout URL. Fixtures gate `risk: medium`.

## Open questions

1. `ExternalJWTAuthority.processAuthLocked` token semantics are out of this record's scope; resolve in the ExternalJWTAuthority record (todo in worklist). resolved: see analysis/records/jicofo/jicofo/src/main/java/org/jitsi/jicofo/auth/ExternalJWTAuthority.md (corpus complete)
2. Whether the `session-invalid` extension element name/namespace matches what the client checks — verify against `SessionInvalidPacketExtension` and the client error handling when building fixtures. Unverified. resolved: client cross-check: lib-jitsi-meet handles the focus error extensions in ChatRoom (analysis/records/lib-jitsi-meet/modules/xmpp/ChatRoom.md); the element/namespace pair is pinned there and in the xmpp/ fixtures
