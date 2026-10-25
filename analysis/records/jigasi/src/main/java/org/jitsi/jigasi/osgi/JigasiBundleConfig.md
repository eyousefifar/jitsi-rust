---
id: jigasi:src/main/java/org/jitsi/jigasi/osgi/JigasiBundleConfig.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/osgi/JigasiBundleConfig.java
lang: java
loc: 127
kind: source
priority: 1
target: sip
subsystem: sip.bootstrap
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [config]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/Main.java]]"
---
## Purpose

`JigasiBundleConfig` installs the default system properties that turn libjitsi's media stack into a server stack: real audio output off, desktop audio systems off, video off, RTP pacing off, muted-audio dropping on (jigasi:src/main/java/org/jitsi/jigasi/osgi/JigasiBundleConfig.java:50-108). It runs before the OSGi framework starts.

## In the system

`Main.main` calls `setSystemPropertyDefaults` just before booting the framework and the SIP/Jabber protocol activators (jigasi:src/main/java/org/jitsi/jigasi/Main.java:278-282). The constants come from `MediaServiceImpl`, `DeviceConfiguration`, `SsrcTransformEngine`, and `OperationSetTelephonyConferencingJabberImpl` inside libjitsi and sip-communicator (`unverified` property default values there — not in `reference/`).

## Behavior notes

1. Defaults only: a property already set in the JVM wins; `setSystemPropertyDefaults` writes a value only when `System.getProperty(key) == null` (JigasiBundleConfig.java:115-126).
2. Video capture is disabled by default; audio is NOT disabled (`DISABLE_AUDIO_SUPPORT_PNAME` = false) because the SIP leg needs real audio (JigasiBundleConfig.java:61-68).
3. The audio system is forced to `audiosilence` and PortAudio plus PulseAudio device systems are disabled, so jigasi generates/sinks audio inside libjitsi without touching host devices (JigasiBundleConfig.java:70-78).
4. COIN notifications (conference-info RTCP events to the SIP side) are disabled (JigasiBundleConfig.java:81-83).
5. RTP pacing threshold is set to `Integer.MAX_VALUE`, i.e. pacing effectively off; the comment says pacing makes no sense for a server (JigasiBundleConfig.java:85-89).
6. RFC 6464 muted-audio dropping is enabled in `SsrcTransformEngine`'s reverse transform, so silent packets with audio level headers are dropped on receive (JigasiBundleConfig.java:91-98).
7. `PNAME_CONFIGURATION_FILE_IS_READ_ONLY` defaults to true but respects an explicit `-D` override (JigasiBundleConfig.java:100-105).

## Rust design

This file ports as the `sip` crate's default config layer: a function that fills absent keys of the `Config` struct before validation (docs/07 names `config` for configuration). Facts 3, 5, and 6 are media-behavior switches and must survive: the `sip` audio pipeline runs silence-source/sink by default, no send-side pacing, and receive-side muted-audio drop keyed on the RFC 6464 audio-level extension. Facts 1 and 7 collapse into Rust config precedence: CLI > env > file > built-in defaults, so "explicit wins over default" holds structurally.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist (docs/10#5): one-time startup work on a 127-line map. No per-message path exists. Facts 5-6 change steady-state media CPU, but that benefit belongs to the media pipeline records, not this config writer. |

## Tests and fixtures

No upstream test (`src/test` has no `JigasiBundleConfigTest`). Port-level tests: defaults apply when keys are absent, explicit config wins (fact 1), and the effective config for facts 3/5/6 equals upstream's values. No fixture needed; `risk: low`.

## Open questions

1. The exact libjitsi semantics behind `audiosilence` and `DROP_MUTED_AUDIO_SOURCE_IN_REVERSE_TRANSFORM` are `unverified`; they land with the `sip` crate media records. Resolve from libjitsi sources or a captured RTP trace with muted endpoints. blocked: needs live capture or deployment survey — not statically answerable

## 