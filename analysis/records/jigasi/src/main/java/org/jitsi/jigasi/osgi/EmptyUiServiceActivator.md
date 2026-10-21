---
id: jigasi:src/main/java/org/jitsi/jigasi/osgi/EmptyUiServiceActivator.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/osgi/EmptyUiServiceActivator.java
lang: java
loc: 312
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
  - "[[jigasi:src/main/java/org/jitsi/jigasi/ServerSecurityAuthority.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/Main.java]]"
---

## Purpose

`EmptyUiServiceActivator` registers a no-op `UIService` so the desktop-only sip-communicator GUI service exists on a headless server (jigasi:src/main/java/org/jitsi/jigasi/osgi/EmptyUiServiceActivator.java:21-304). 290 of its 312 lines are stub methods that return `null`, `false`, or nothing. One method is live and load-bearing.

## In the system

`Main` puts it in the core activator list at the end of Main's activator list (Main.java:329-331, after ProtocolProviderActivator) (jigasi:src/main/java/org/jitsi/jigasi/Main.java:330). `ServerSecurityAuthority` comes from sip-communicator's protocol layer (`unverified` — not in `reference/`).

## Behavior notes

1. All window, chat, and container methods are stubs: null windows, empty listeners, `isVisible` false, `isExportedWindowSupported` false (EmptyUiServiceActivator.java:23-304).
2. The one live behavior: `getDefaultSecurityAuthority(provider)` returns a `ServerSecurityAuthority` seeded with the provider's stored account password (EmptyUiServiceActivator.java:161-167). The SIP and XMPP protocol stacks call this during registration when credentials are needed; the stub means "answer with the configured password, never prompt".
3. `createCall` and `startChat` are silent no-ops, so any accidental UI-driven call path does nothing (EmptyUiServiceActivator.java:249-260).

## Rust design

Drop. The Rust `sip` crate has no GUI boundary; the registration code path supplies the configured password directly to the SIP registrar and the XMPP client, which is exactly the behavior the stub forces (fact 2). The no-op UI surface (fact 1) has no consumer to satisfy once OSGi is gone. This is the docs/11 section 3.1 rule 3 reason. Port note: when building the registration flow, do not add an interactive credential prompt; unresolved credentials must fail startup with a config error, matching the headless semantics.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | No data path. One object registration at startup; stubs are never on a call path. |

## Tests and fixtures

None. No upstream test targets this activator. The behavior worth testing in the Rust port (fact 2) is covered by the registration tests of the `sip` crate's provider module, not here.

## Open questions

none
