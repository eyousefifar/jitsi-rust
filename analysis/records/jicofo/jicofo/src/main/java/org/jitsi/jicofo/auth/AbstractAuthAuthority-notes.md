# AbstractAuthAuthority notes

Deeper material for [AbstractAuthAuthority.md](AbstractAuthAuthority.md). Citations are `jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AbstractAuthAuthority.java:<lines>` unless marked.

## 1. The end-to-end authentication flow

1. Client sends `conference` IQ. `ConferenceIqHandler` builds the response, advertises `authentication=true` (+`externalAuth`) when an authority exists, and calls `authAuthority.processAuthentication(query, response)` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt:106-124, 244-275).
2. Without a session id (first join under auth): `processAuthLocked` (subclass) runs the decision. For XMPP-domain auth the XMPP server already did the real login, so the authority only needs `machineUID` to create the session and then binds the peer JID immediately (jicofo:.../XMPPDomainAuthAuthority.java:80-104). For external auth the flow instead fails the request until the user visits the login URL and re-submits (the `createLoginUrl` hook, AbstractAuthAuthority.java interface 48-50; details belong to the ExternalJWTAuthority record).
3. `authenticateJidWithSession` binds peer JID -> session, fires `jidAuthenticated` to listeners, touches the timestamp, and writes `identity` + `session-id` into the IQ response (424-441).
4. Client stores the returned `session-id` (`Settings.sessionId`), and every later `conference` IQ carries it; the response re-carries `identity` (lib-jitsi-meet:modules/xmpp/moderator.js:616-637, 400-411).
5. On join, `AuthenticationRoleManager` grants MUC ownership to members whose `getSessionForJid` is non-null, and on `jidAuthenticated` events grants ownership live (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManager.kt:123-166).
6. Logout: `logout` IQ (element `logout`, same namespace as `conference`, jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/LogoutIq.java:36-41) returns the logout URL and destroys the session (AbstractAuthAuthority.java:446-473).

## 2. Locking model and its one hole

- `syncRoot` guards create/destroy/expire/conference-ended/processAuthentication (147, 267, 292, 354, 513).
- `getSession(String)` intentionally skips the lock (234-237); correct only because the store is a `ConcurrentHashMap`. The comment records the author's uncertainty (74-84).
- `AuthenticationSession` itself is not thread-safe; safety comes entirely from the callers' locking (see the AuthenticationSession record).
- Rust port: collapse this into a single owning task or `DashMap` + per-session `Mutex<Option<Jid>>`; the observable contract is that `processAuthentication` decisions are serialized and that a session's jid binding is atomic with listener notification.

## 3. Expiry semantics

- Poll every `EXPIRE_POLLING_INTERVAL = 10 s` (51), first run after the same interval (490).
- A session expires when `now - activityTimestamp > authenticationLifetime` (520-523).
- `touch()` happens only in `authenticateJidWithSession` (436). Joins that do not reach that call do not refresh the session.
- `conferenceEnded` purges room-bound sessions when `enableAutoLogin == false` (285-308). Note the inverted naming: auto login enabled means sessions survive conference end.

## 4. Error vocabulary (via ErrorFactory)

| Situation | Error | Source |
|---|---|---|
| Unknown session id | `not-acceptable` + `session-invalid` extension | AbstractAuthAuthority.java:389-393; ErrorFactory.java:50-66 |
| machineUID mismatch | `not-acceptable` + text "machine UID mismatch or empty" | AbstractAuthAuthority.java:395-402; ErrorFactory.java:76-87 |
| New room, unauthenticated user | `not-authorized` + text "not authorized user domain" | ConferenceIqHandler.kt:267-272; ErrorFactory.java:36-43 |
| Logout with unknown session | session-invalid response | AbstractAuthAuthority.java:452-456 |

The client parses the error element's first child tag name and message text (lib-jitsi-meet:modules/xmpp/moderator.js:632-637), so the exact conditions and the `session-invalid` extension element matter for wire compatibility.

## 5. Rust module shape

```
trait AuthenticationAuthority {
    fn create_login_url(&self, muid, peer, room, popup) -> String;
    fn process_authentication(&self, query: &ConferenceIq, response: &mut ConferenceIq) -> Option<IqError>;
    fn process_logout(&self, iq: &LogoutIq) -> Result<LogoutIq, IqError>;
    fn session_for_jid(&self, jid: &Jid) -> Option<String>;
    fn user_identity(&self, jid: &Jid) -> Option<String>;
    fn is_external(&self) -> bool;
}
struct SessionStore { by_id: DashMap<String, Session>, by_jid: DashMap<Jid, String>, ... }
```
Expiry: `tokio::sync::broadcast` not needed; one interval task sweeping `by_id` (keep the 10 s period and the strict `>` comparison for parity).
