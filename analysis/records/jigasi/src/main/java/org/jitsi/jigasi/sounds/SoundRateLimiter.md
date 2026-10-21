---
id: jigasi:src/main/java/org/jitsi/jigasi/sounds/SoundRateLimiter.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/sounds/SoundRateLimiter.java
lang: java
loc: 88
kind: source
priority: 1
target: sip
subsystem: sip.ivr
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/sounds/SoundNotificationManager.java]]"
---

## Purpose

`SoundRateLimiter` is a one-shot cooldown timer for sound notifications. It answers one question: is this sound still within its silence window since the last allowed play?

## In the system

Only `SoundNotificationManager` uses it, with three lazy instances and windows of 30 s (participant joined), 30 s (participant left), and 10 s (recording on) (jigasi:src/main/java/org/jitsi/jigasi/sounds/SoundNotificationManager.java:175, 180, 185, 838-878). Callers gate playback with `!limiter.on()` (SoundNotificationManager.java:290, 438, 773, 799) and `reset()` all instances when the JVB call ends (SoundNotificationManager.java:580-593).

## Behavior notes

1. `on()` returns true only while silenced: a `null` start point means the first call is allowed and starts the window via CAS (SoundRateLimiter.java:54-59).
2. Once the elapsed time since the window start reaches the timeout, the window restarts at now and the sound is allowed (SoundRateLimiter.java:72-76). This is a fixed window from the last allowed fire, not a sliding window.
3. `reset()` clears the start point so the next `on()` is allowed (SoundRateLimiter.java:84-87).
4. The state is one atomic reference; concurrent callers can race the window restart (SoundRateLimiter.java:31, 68-76), but callers are single-threaded MUC/SMACK callback paths in practice (`unverified` for all paths).

## Rust design

An `Option<Instant>` field in the session actor with `try_fire(&mut self, now: Instant) -> bool`, mirroring facts 1-3. The atomics disappear because the actor owns the state single-threaded. Window constants (30 s, 30 s, 10 s) live with the manager's notification handlers.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. Checklist (docs/10#5): two field reads and one compare per call, called once per notification event, never per packet or per frame. Nothing to optimize.

## Tests and fixtures

Reason tests_to_port is empty: no upstream test covers this class. Port-level tests: first call allowed, call inside window silenced, call after window allowed and restarts the window (facts 1-2), reset clears (fact 3). No fixtures needed.

## Open questions

none
