---
id: jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AuthenticationSession.java
repo: jicofo
path: jicofo/src/main/java/org/jitsi/jicofo/auth/AuthenticationSession.java
lang: java
loc: 173
kind: source
priority: 1
target: focus
subsystem: focus.auth
status: done
decision: port
risk: low
requirements: [R-fc-003]
touchpoints: ["session-id/identity attributes"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["focus-iq/"]
links:
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AbstractAuthAuthority.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManager.kt]]"
---

## Purpose

One authenticated user session: immutable `machineUID`/`sessionId`/`userIdentity`, mutable activity timestamp and bound JID, optional room binding (jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AuthenticationSession.java:30-85). It is the value stored in the authority's session map.

## In the system

Constructed only by `AbstractAuthAuthority.createNewSession` (jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AbstractAuthAuthority.java:144-162). Mutated only by `authenticateJidWithSession` (`setUserJabberId`, `touch`, AbstractAuthAuthority.java:429-436). Read by the lookup helpers, the expiry task (AbstractAuthAuthority.java:520-523), `conferenceEnded` (room match, 300), and `AuthenticationRoleManager` member matching via `getUserJabberId` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManager.kt:123-130 indirectly through getSessionForJid).

## Behavior notes

1. The three constructor arguments are `Objects.requireNonNull`-checked; `roomName` may be null (jicofo:.../AuthenticationSession.java:77-85).
2. `machineUID` lets "a single user login from different locations at the same time" — one session per (identity, machine) pair (AuthenticationSession.java:33-37).
3. `userJabberId` is the "recently used" JID binding: it is overwritten on re-authentication, not appended (AuthenticationSession.java:57-60, 133-136).
4. `touch()` resets the activity timestamp to now; it is the only expiry-refresh path (AuthenticationSession.java:115-118).
5. `roomName` is optional and used only by the conference-end purge (AbstractAuthAuthority.java:300).
6. The class is not synchronized; thread safety is the caller's (the authority's `syncRoot`, AbstractAuthAuthority.java:74-84).
7. `toString()` includes identity, JID, session id, machine UID, and age in seconds — used in log lines (AuthenticationSession.java:159-172).

## Rust design

Port as a plain struct with the immutable triple as owned fields and `jid: Option<Jid>`; wrap in `Arc` inside the store. `touch` takes `&self` with an `AtomicU64` millis timestamp, removing the caller-lock dependency of fact 6 for the one field that mutates concurrently. Keep `room: Option<EntityBareJid>`. No behavior changes.

## Performance opportunities

none applies — a small value object; allocation happens once per session creation, and sessions live for `authenticationLifetime` (docs/10-performance-playbook.md#5).

## Tests and fixtures

No dedicated upstream test; covered through `XMPPDomainAuthAuthorityTest.kt` (cited in the AbstractAuthAuthority record). Fixture `focus-iq/`: the session create/bind round trip of facts 2-4.

## Open questions

none
