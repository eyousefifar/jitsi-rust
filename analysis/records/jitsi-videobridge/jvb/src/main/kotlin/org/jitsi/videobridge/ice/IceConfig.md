---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ice/IceConfig.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/ice/IceConfig.kt
lang: kt
loc: 106
kind: source
priority: 1
target: bridge
subsystem: control.config
status: done
decision: port
risk: low
requirements: [R-mx-008]
touchpoints: ["ICE"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["config/ice.yaml"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ice/Harvesters.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ice/IceConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceTransport.kt]]"
---

## Purpose

Config holder for the ICE layer: single UDP port, ufrag prefix, keep-alive and nomination strategies, remote-candidate resolution, private-candidate advertisement, and the three ICE-restart knobs (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ice/IceConfig.kt:27-101). Pure `metaconfig` delegation, one singleton.

## In the system

`Harvesters` reads `port` (Harvesters.kt:41). `IceTransport` reads everything else: `ufragPrefix` and agent construction (IceTransport.kt:122), `nominationStrategy` (260), `keepAliveStrategy` (264), `restartEnabled`/`restartTimeout`/`restartTransitionWindow` (453, 460, 629), `resolveRemoteCandidates` (879), `advertisePrivateCandidates` (1179, 1197), and debug state (808-810).

## Behavior notes

1. `port`: legacy alias `org.jitsi.videobridge.SINGLE_PORT_HARVESTER_PORT`, new key `videobridge.ice.udp.port` (IceConfig.kt:31-34).
2. `ufragPrefix` is optional (`optionalconfig`, nullable): when absent ice4j generates unprefixes ufrags (IceConfig.kt:39-42). The prefix exists so operators can firewall-identify bridge STUN traffic; the exact ufrag format is ice4j: unverified here.
3. `keepAliveStrategy` and `nominationStrategy` parse from strings via ice4j enums; legacy alias only for keep-alive (IceConfig.kt:44-64).
4. `resolveRemoteCandidates` and `advertisePrivateCandidates` are new-config-only booleans (IceConfig.kt:53-72). The private-candidate flag gates candidate filtering, which is wire-visible in transport descriptions.
5. The restart trio (`videobridge.ice.restart.enabled|timeout|transition-window`) is new-config-only; the doc comments define the make-before-break semantics: a second agent runs alongside, old agent lingers `transition-window` so in-flight checks are answered, and a non-positive timeout disables restarts (IceConfig.kt:74-100). IceTransport consumes them at 453-535, 618-629.

## Rust design

An `IceConfig` struct in the same layered config port as the other `*Config` records, resolved once at startup: `port: u16`, `ufrag_prefix: Option<String>`, `keep_alive_strategy`/`nomination_strategy` as enums with `from_str` mirroring ice4j's accepted strings (the accepted values are part of deployment config surface; carry the names over exactly), `resolve_remote_candidates: bool`, `advertise_private_candidates: bool`, and `restart: { enabled, timeout, transition_window }`. Restart semantics belong to the IceTransport port; this record only fixes the keys and defaults from `reference.conf`.

## Performance opportunities

none applies. Startup-only config; no data path.

## Tests and fixtures

No upstream unit test (none found under `jvb/src/test` for ice config). Fixture `config/ice.yaml` exercising each key, the legacy aliases, and a non-positive restart timeout (restart disabled). Acceptance: parsed values equal the documented defaults in `jvb/src/main/resources/reference.conf`.

## Open questions

none.
