---
id: jigasi:src/main/java/org/jitsi/jigasi/health/SipHealthPeriodicChecker.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/health/SipHealthPeriodicChecker.java
lang: java
loc: 453
kind: source
priority: 1
target: sip
subsystem: health
status: done
decision: port
risk: medium
requirements: [R-fc-010]
touchpoints: []
rust_crates: [tokio, tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: ["sip/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/health/Health.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/sounds/SoundNotificationManager.java]]"
---
## Purpose

Probes the SIP registration path end to end by placing a real call to a configured health-check SIP URI every 5 minutes and requiring received audio within 10 seconds. `Health.check()` reads only its cached verdict (SipHealthPeriodicChecker.java:39-44, 179-212).

## In the system

Only `Health.start()` constructs it through `create(gw)` (Health.java:66-69), which requires `HEALTH_CHECK_SIP_URI` and returns null without it (SipHealthPeriodicChecker.java:157-176). The gateway registration state gates each verdict (189-193). It reuses `SoundNotificationManager.injectSoundFile` with the `sounds/Alone.opus` asset to push audio into the check call (314-315; SoundNotificationManager.java:85, 318).

## Behavior notes

1. Configuration: interval `HEALTH_CHECK_INTERVAL` (default 5 min), staleness `HEALTH_CHECK_TIMEOUT` (default 10 min), required `HEALTH_CHECK_SIP_URI`; empty URI means no checker at all, with a warning (SipHealthPeriodicChecker.java:58-93, SipHealthPeriodicChecker.java:157-176).
2. `check()` is cache-only: unregistered provider fails immediately; a result older than the timeout fails with the age in the message; a stored failure is rethrown; otherwise OK (SipHealthPeriodicChecker.java:186-212).
3. `doRun` stores `lastResult`/`lastResultMs` after the check completes and, on failure, schedules one retry after 60 s on a fresh `java.util.Timer` (SipHealthPeriodicChecker.java:226-267). The retry does not reschedule further (SipHealthPeriodicChecker.java:262).
4. `doCheck` creates a call to the health URI with an inline conference whose audio device is a `TranscribingAudioMixerMediaDevice` over a silence device; its receive callback sets `receivedBuffer` and opens the latch (SipHealthPeriodicChecker.java:328-350).
5. On peer `CONNECTED`, a task on the static single-thread `injectSoundExecutor` loops `injectSoundFile(PARTICIPANT_ALONE)` once per second, bounded by the 10 s window, so the far side hears audio and can echo RTP back (SipHealthPeriodicChecker.java:304-324; CALL_ESTABLISH_TIMEOUT 10 s at 88).
6. The latch awaits 10 s for either first received audio or `CALL_ENDED`; afterwards all peers are hung up with failures ignored (SipHealthPeriodicChecker.java:354-378). No received audio raises "Health check call failed with no media!" optionally with a full thread dump under `HEALTH_CHECK_DEBUG_ENABLED` (SipHealthPeriodicChecker.java:380-388, SipHealthPeriodicChecker.java:395-452).
7. A check in flight overlaps nothing upstream: the periodic runner is single-threaded, but a stuck `doCheck` delays later ticks because the latch await blocks the runner thread (SipHealthPeriodicChecker.java:366; period applies post-run per `PeriodicRunnableWithObject`).

## Rust design

One checker task in `crates/sip/src/health`: `tokio::time::interval(interval)` loop calling `async fn probe(sip: &SipClient) -> Result<(), HealthError>`. The probe dials the health URI through the SIP client, awaits either `first_media_received` (a oneshot fired by the media pipeline's receive hook, replacing the mixer callback latch, fact 4) or call-ended or a 10 s timeout (fact 6), then hangs up. The CONNECTED-triggered audio injection (fact 5) becomes a task sending the same `Alone.opus` frames on a 1 s loop until the probe window closes. Verdict cache is `Mutex<(Option<HealthError>, Instant)>` read by `Health.check()` (fact 2). Failure retry (fact 3) is a `sleep(60 s)` and one re-probe. Thread dump (fact 6) is dropped; Rust diagnostics log task states instead. Wire behavior identical: same SIP URI, same call establishment, same 10 s media budget.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Await-based probe instead of a blocking latch on the runner thread | A hung probe cannot delay other work; the interval stays accurate | low | Checklist item 3: the 10 s latch await parks the shared runner thread (fact 7); an async probe holds no thread while waiting |

Checklist (docs/10#5): 1. allocations: one call setup per 5 min, negligible. 2. copies: audio frames through the inject loop only, bounded by the 10 s window (fact 5). 3. locks: the latch plus static executor (facts 5, 7), removed. 4. syscalls: two SIP transactions and one media flow per probe, unchanged. 5. at 10x: N/A, one checker per process. 6. technique: timers-as-tasks (docs/09#3.2). Media bytes here are a probe fixture, not a service path.

## Tests and fixtures

No upstream test. Port-level tests: no-URI disables the checker (fact 1); unregistered provider fails `check()` (fact 2); stale result fails with the age (fact 2); failure triggers exactly one 60 s retry (fact 3); media within window passes, silence fails with the message (facts 4-6). Fixture: `sip/` health-check call capture (INVITE to the health URI, 200/OK, RTP flow) plus the `Alone.opus` sound asset.

## Open questions

1. `PeriodicRunnableWithObject`'s exact scheduling semantics (period measured between run starts or ends) are in jitsi-utils, outside `reference/`; `unverified`. Confirm before pinning the interval behavior in a test. blocked: needs live capture or deployment survey — not statically answerable
2. Whether the health call reuses the gateway's registered SIP account credentials only, or can target arbitrary URIs, depends on the op-set dial path (`unverified` here); the fixture capture settles it. blocked: needs live capture or deployment survey — not statically answerable

## 