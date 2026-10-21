---
id: jigasi:src/main/java/org/jitsi/jigasi/osgi/EmptyMasterPasswordInputServiceActivator.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/osgi/EmptyMasterPasswordInputServiceActivator.java
lang: java
loc: 21
kind: source
priority: 1
target: sip
subsystem: sip.bootstrap
status: done
decision: drop
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/Main.java]]"
---

## Purpose

`EmptyMasterPasswordInputServiceActivator` registers a `MasterPasswordInputService` that always answers `null` (jigasi:src/main/java/org/jitsi/jigasi/osgi/EmptyMasterPasswordInputServiceActivator.java:12-13). It is a 21-line headless stub so that the sip-communicator credentials-storage bundle finds the service on a server.

## In the system

`Main` puts it last in the core activator list (jigasi:src/main/java/org/jitsi/jigasi/Main.java:331). `CredentialsStorageActivator` sits earlier in the same list (jigasi:src/main/java/org/jitsi/jigasi/Main.java:317). The consumer of the service is sip-communicator's credentials storage (`unverified` — not in `reference/`).

## Behavior notes

1. The registered service is the lambda `prevSuccess -> null`: no master password is ever supplied, so encrypted credential stores can never be unlocked interactively (EmptyMasterPasswordInputServiceActivator.java:12-13).
2. `stop` is empty (EmptyMasterPasswordInputServiceActivator.java:16-20).

## Rust design

Drop. The `sip` crate stores XMPP/SIP account credentials in its plain config file the same way headless jigasi does; there is no interactive master-password flow to port. Dropping is safe because the upstream behavior on every deployment path is already "return null" (fact 1). This is the reason paragraph required by docs/11 section 3.1 rule 3.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | No data path. One service registration at startup. |

## Tests and fixtures

None. No upstream test, nothing observable to port.

## Open questions

none
