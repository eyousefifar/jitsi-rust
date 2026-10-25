---
id: jigasi:src/main/java/org/jitsi/jigasi/ServerSecurityAuthority.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/ServerSecurityAuthority.java
lang: java
loc: 92
kind: source
priority: 1
target: sip
subsystem: sip.registration
status: done
decision: port
risk: low
requirements: [R-fc-001]
touchpoints: []
rust_crates: [tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/util/RegisterThread.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/osgi/EmptyUiServiceActivator.java]]"
---
## Purpose

Headless stand-in for the sip-communicator UI credential prompt. It answers registration credential requests with the configured password and never asks a human (ServerSecurityAuthority.java:24-31, 53-72).

## In the system

`RegisterThread` passes it to `pps.register` for both the SIP account (called from `SipGateway.setSipProvider`, SipGateway.java:112) and the throwaway XMPP accounts of `JvbConference` (RegisterThread.java:59). `EmptyUiServiceActivator.getDefaultSecurityAuthority` returns one seeded with the account's stored password, replacing the whole UI service (EmptyUiServiceActivator.java:160-166). The `JvbConference` password-callback comment at JvbConference.java:1923-1926 documents the same flow for wrong-password retries.

## Behavior notes

1. `obtainCredentials(realm, defaults, reasonCode)` returns `null` on `WRONG_PASSWORD` or `WRONG_USERNAME`; the provider stops retrying and the registration fails (ServerSecurityAuthority.java:58-64). There is no retry prompt.
2. Otherwise it injects the configured password into the default credentials when the trimmed password is non-empty and returns them (66-71). Username, realm, and other defaults pass through untouched.
3. The two-argument overload returns the defaults unchanged (74-79); `isUserNameEditable` is always false (87-91). So the first-registered identity is final per provider instance.

## Rust design

No port of the interface. In `crates/sip` (and the shared XMPP client stack) registration is `async fn register(account: &AccountConfig) -> Result<Registration, RegisterError>`; the "security authority" question collapses to passing the password in and mapping an auth failure to `RegisterError::BadCredentials` (fact 1). One `EmptyUiServiceActivator` behavior survives: auto-reuse of the stored account password (fact 2), which is just reading the config. The change is safe because the upstream type has no state beyond the password string (44-51).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Runs once per account registration; the checklist (docs/10#5) items 1-5 all target per-packet or per-message costs |

## Tests and fixtures

No dedicated upstream test; `src/test/java/org/jitsi/jigasi/` exercises registration only through mocks. `decision: port` reason: the behavior is three `if` statements; port-level tests belong to the registration flow in the `SipGateway` and `JvbConference` records (wrong-password gives up, stored password reuse). No fixture needed on its own; the SIP registration fixtures listed there cover it.

## Open questions

1. Whether sip-communicator calls the two-argument `obtainCredentials` overload anywhere in the jigasi registration path is `unverified` (the class lives in sip-communicator, outside `reference/`). Resolve with a captured SIP registration trace before porting re-registration. blocked: needs live capture or deployment survey — not statically answerable

## 