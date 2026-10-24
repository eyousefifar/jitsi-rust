---
id: jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AuthenticationListener.java
repo: jicofo
path: jicofo/src/main/java/org/jitsi/jicofo/auth/AuthenticationListener.java
lang: java
loc: 40
kind: source
priority: 1
target: focus
subsystem: focus.auth
status: done
decision: port
risk: low
requirements: [R-fc-003, R-fc-007]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["focus-iq/"]
links:
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AbstractAuthAuthority.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManager.kt]]"
---
## Purpose

Single-callback listener interface for "this real JID is now authenticated as this identity with this session" events (jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AuthenticationListener.java:28-40). It is the push side of authentication; `getSessionForJid` is the pull side.

## In the system

Fired from `AbstractAuthAuthority.notifyUserAuthenticated`, which `authenticateJidWithSession` calls after binding the JID (jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AbstractAuthAuthority.java:335-345, 433). The listener list is a `CopyOnWriteArrayList` (AbstractAuthAuthority.java:91-92). The only subscriber is `AuthenticationRoleManager`, which grants MUC ownership to the freshly authenticated member (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManager.kt:123-133, 166).

## Behavior notes

1. `jidAuthenticated(userJid, authenticatedIdentity, sessionId)` receives the "real user JID (not MUC JID which can be faked)" (jicofo:.../AuthenticationListener.java:34-39).
2. The event fires inside `authenticateJidWithSession`, under the authority's `syncRoot`, before the IQ response is sent (AbstractAuthAuthority.java:424-441, 350-358).
3. `ChatRoomRoleManager` matches the event's JID against room members by their `jid` field — the lazy real-JID lookup (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManager.kt:123-130; ChatRoomMemberImpl.kt:97-104).

## Rust design

Port as a callback channel or a `tokio::sync::broadcast` channel of `Authenticated { jid, identity, session_id }`. Keep the ordering property of fact 2: the grant-ownership work must be queued (upstream enqueues it on the role-manager queue, ChatRoomRoleManager.kt:123-130) rather than run inline under the authority lock.

## Performance opportunities

none applies — one interface, one subscriber, no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

No direct test; covered through `XMPPDomainAuthAuthorityTest.kt` and role-manager tests. Fixture `focus-iq/`: the conference IQ exchange that produces one `jidAuthenticated` event (fact 1-2 flow).

## Open questions

1. Whether the event should fire before or after the IQ response in the Rust async model — upstream fires before (fact 2); keep it unless the ownership grant needs the response. Resolve when porting the conference handler. blocked: port design decision (fire before or after the IQ response in the async model); upstream fires before (fact 2) — keep unless the ownership grant needs otherwise
