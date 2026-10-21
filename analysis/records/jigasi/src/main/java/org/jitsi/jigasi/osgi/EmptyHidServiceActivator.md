---
id: jigasi:src/main/java/org/jitsi/jigasi/osgi/EmptyHidServiceActivator.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/osgi/EmptyHidServiceActivator.java
lang: java
loc: 61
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

`EmptyHidServiceActivator` registers a no-op `HIDService` in OSGi. Every method body is empty: key presses, mouse move, wheel (jigasi:src/main/java/org/jitsi/jigasi/osgi/EmptyHidServiceActivator.java:13-54). It exists so that sip-communicator service lookups for `net.java.sip.communicator.service.hid.HIDService` succeed on a headless server.

## In the system

`Main` puts it in the fixed OSGi bundle list (jigasi:src/main/java/org/jitsi/jigasi/Main.java:329). Nothing in the jigasi tree calls the registered service; consumers live inside sip-communicator's desktop stack (`unverified` — sip-communicator is not in `reference/`).

## Behavior notes

1. Registers an anonymous `HIDService` with all eight methods empty and empty service properties (EmptyHidServiceActivator.java:13-54).
2. `stop` does nothing (EmptyHidServiceActivator.java:57-60).
3. No jigasi code consumes `HIDService` (grep over `reference/jigasi` finds only this file). Its sole purpose is to satisfy another bundle's lookup.

## Rust design

Drop. The Rust `sip` crate has no OSGi and no desktop HID subsystem; there is no consumer to satisfy. The OSGi service-lookup pattern this file works around disappears with the framework. This is the documented one-paragraph reason for `decision: drop` (docs/11 section 3.1 rule 3).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | No data path. The file registers an empty object once at startup. |

## Tests and fixtures

None. Nothing to port; upstream has no test for it.

## Open questions

none
