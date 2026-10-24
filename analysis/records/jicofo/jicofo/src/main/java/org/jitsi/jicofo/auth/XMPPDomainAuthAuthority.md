---
id: jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/XMPPDomainAuthAuthority.java
repo: jicofo
path: jicofo/src/main/java/org/jitsi/jicofo/auth/XMPPDomainAuthAuthority.java
lang: java
loc: 127
kind: source
priority: 1
target: focus
subsystem: control.auth
status: done
decision: port
risk: medium
requirements: [R-fc-003, R-fc-007]
touchpoints: ["<conference> (http://jitsi.org/protocol/focus)", "login-url family"]
rust_crates: [tokio, dashmap]
perf_items: 1
tests_to_port: ["jicofo/src/test/kotlin/org/jitsi/jicofo/auth/XMPPDomainAuthAuthorityTest.kt"]
fixtures_needed: ["focus-iq/"]
links:
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AuthenticationAuthority.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AbstractAuthAuthority.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/ExternalJWTAuthority.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/ErrorFactory.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManager.kt]]"
---
## Purpose

Authenticates conference-IQ senders whose JID domain equals one trusted domain (docs/03-control-plane.md#2.1 row "Auth"). It creates or reuses an `AuthenticationSession`, binds the sender JID to it, and returns the session id and identity in the conference IQ result.

## In the system

Constructed only by `JicofoServices.createAuthenticationAuthority` when `AuthConfig.type == XMPP`, with the login URL as the trusted domain (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt:185-201). `ConferenceIqHandler.processExtensions` calls `processAuthentication` on every non-breakout conference IQ and refuses new-room creation for senders without an identity (ConferenceIqHandler.kt:260-272). `AuthenticationRoleManager` grants owner to members whose JID has a session (`getSessionForJid`, ChatRoomRoleManager.kt:120-145), which is why this class also feeds R-fc-007.

## Behavior notes

1. `processAuthLocked` runs under the base-class `syncRoot` (AbstractAuthAuthority.java:351-358). It first runs `verifySession`: a non-blank session id that is unknown yields `session-invalid`; a machine-UID mismatch yields `not-acceptable` (AbstractAuthAuthority.java:381-405).
2. With no session yet, a sender on the trusted domain gets a new session keyed by machine-UID + bare JID + room; a blank machine-UID gets `not-acceptable` with a literal attribute name in the message (jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/XMPPDomainAuthAuthority.java:83-94).
3. A sender whose domain differs and who has no session returns null (success) here; the not-authorized gate lives in `ConferenceIqHandler` (fact above, ConferenceIqHandler.kt:269).
4. `authenticateJidWithSession` rebinds the session to the peer JID, notifies `AuthenticationListener`s (which drive owner grants), refreshes the activity timestamp, and writes `identity` + `session-id` into the response (AbstractAuthAuthority.java:424-441).
5. `createLoginUrl` returns `"./<room-localpart>?login=true"`; `isExternal` is false; `createLogoutUrl` is null (XMPPDomainAuthAuthority.java:107-126).
6. Inherited lifecycle: a 10-second timer expires sessions idle longer than the configured lifetime (AbstractAuthAuthority.java:51, 487-491, 508-530); when auto login is disabled, ended conferences destroy their room's sessions (lines 285-308).
7. Wire consequence: after authentication, Prosody plugins and clients key on `session-id` in the conference IQ result; the value is a UUID minted collision-free against live sessions (AbstractAuthAuthority.java:144-179).

## Rust design

`enum AuthAuthority { XmppDomain { domain: DomainBareJid }, ExternalJwt { domain: DomainBareJid } }` sharing one `SessionStore`: `DashMap<String, AuthSession>` keyed by session id plus secondary indexes `DashMap<(String, String), String>` (machine-UID+identity) and `DashMap<Jid, String>` to remove the O(n) scans. The 10-second expiry timer becomes one `tokio::time::interval` task. `process_authentication(&self, query, response) -> Option<IqError>` keeps upstream's result contract: `None` means continue, `Some` is the error IQ to send. Listener notification becomes a `tokio::sync::mpsc` event to the conference actor (owner grants), preserving ordering per connection.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Index sessions by peer JID and machine-UID; `getUserIdentity` linearly scans every session and runs on each conference IQ (ConferenceIqHandler.kt:270; AbstractAuthAuthority.java:122-132, 216-225) | O(n) to O(1) per join IQ | low | Checklist item 5: at 10x scale (thousands of live sessions) every join pays a full scan under `syncRoot`, serializing joins |

## Tests and fixtures

Port `jicofo/src/test/kotlin/org/jitsi/jicofo/auth/XMPPDomainAuthAuthorityTest.kt`. Its cases cover: guest-domain sender without session gets `not-authorized`; auth-domain sender gets a fresh `session-id`; guest-domain sender joins an existing room; session reuse across rooms; machine-UID mismatch. Fixture: `focus-iq/` conference IQ set/result/error pairs with `session-id` and `identity` attributes.

## Open questions

1. Whether `session.setUserJabberId` rebinding (fact 4) must reject a second distinct JID, or intentionally rebinding (device switch) is the documented behavior; upstream just overwrites. Resolve with the Prosody `mod_auth_jitsi` behavior in `reference/prosody-plugins` during the xmpp crate pass. resolved: the auth-side contract is documented by analysis/records/jitsi-meet/resources/prosody-plugins/mod_auth_jitsi.md; upstream simply overwrites the binding (the record's fact 4) — the port keeps overwrite semantics and flags any policy change as a deviation
