---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/LoudestConfig.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/LoudestConfig.kt
lang: kt
kind: source
loc: 50
priority: 1
target: bridge
subsystem: control.config
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/ConferenceSpeechActivity.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java]]"
---

## Purpose

Holds the five `videobridge.loudest.*` settings that control loudest-speaker audio routing. It is a private-constructor singleton of static config delegates. It owns no behavior.

## In the system

`ConferenceSpeechActivity` reads `routeLoudestOnly`, `numLoudest`, `energyExpireTime`, and `energyAlphaPct` once at construction. It pushes the values into `DominantSpeakerIdentification.setLoudestConfig` (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/ConferenceSpeechActivity.java:133-137). `Conference` snapshots `routeLoudestOnly` into a field (Conference.java:217), checks it before touching the ranking (Conference.java:1357), and applies the `alwaysRouteDominant` and `numLoudest` rules when it turns a speaker ranking into routing (Conference.java:1562-1566).

The settings gate the "route only N loudest audio streams" optimization. With `route-loudest-only = false` the bridge forwards all audio (jitsi-videobridge:jvb/src/main/resources/reference.conf:374-376).

## Behavior notes

1. `routeLoudestOnly` reads `videobridge.loudest.route-loudest-only`, default `false` (LoudestConfig.kt:26-28; reference.conf:375).
2. `numLoudest` reads `videobridge.loudest.num-loudest`, default `3`. It counts the loudest speakers that receive routed audio (LoudestConfig.kt:31-33; reference.conf:378-379).
3. `alwaysRouteDominant` reads `videobridge.loudest.always-route-dominant`, default `true`. The dominant speaker keeps audio even outside the loudest set (LoudestConfig.kt:36-38; reference.conf:381-382; Conference.java:1564).
4. `energyExpireTime` reads `videobridge.loudest.energy-expire-time`, default 150 ms. A speaker drops off the loudest list after this time without audio (LoudestConfig.kt:41-43; reference.conf:385-387). `ConferenceSpeechActivity` converts it to integer milliseconds (ConferenceSpeechActivity.java:136).
5. `energyAlphaPct` reads `videobridge.loudest.energy-alpha-pct`, default `50`. It is the exponential-smoothing alpha times 100 (LoudestConfig.kt:46-48; reference.conf:388-389).
6. Every delegate resolves at first class use through `JitsiConfig.newConfig`. A missing key makes first access throw; the reference.conf defaults prevent that in practice (LoudestConfig.kt:23-49).
7. The values are `val` delegates: one read per JVM, cached forever. A runtime config reload does not change them (LoudestConfig.kt:26-48).

## Rust design

One `LoudestConfig` struct in `crates/bridge` config module: `route_loudest_only: bool`, `num_loudest: u32`, `always_route_dominant: bool`, `energy_expire_time: Duration`, `energy_alpha_pct: u32`. Load once at startup from the config layer (docs/07 section 3 uses `figment` or `config` for `reference.conf`-style files). Freeze it in an `Arc` next to the other `*Config` structs. The port must keep the same key names and defaults so existing deployments work unchanged. `energyAlphaPct` stays as an integer percent; the port divides by 100 only where smoothing runs, to keep config parity.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Pure config constants; read once at startup. No data path, no allocations, no locks (docs/10-performance-playbook.md#5) |

## Tests and fixtures

No upstream test targets this file; the worklist has no `test_of` entry for it (unverified beyond the worklist). The port test asserts the defaults of facts 1-5 load from an embedded reference config. No wire fixture is needed. `decision: port` with `tests_to_port` empty per docs/11 section 3.1 rule 2: the file is six constant reads.

## Open questions

- None.
