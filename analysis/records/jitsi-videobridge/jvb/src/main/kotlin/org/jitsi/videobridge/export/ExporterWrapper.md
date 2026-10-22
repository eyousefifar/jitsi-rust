---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/export/ExporterWrapper.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/export/ExporterWrapper.kt
lang: kt
loc: 284
kind: source
priority: 1
target: bridge
subsystem: control.export
status: done
decision: port
risk: medium
requirements: [R-mx-009]
touchpoints: ["connect@jitsi:colibri2", "mediajson"]
rust_crates: [tokio]
perf_items: 1
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/export/ExporterWrapperTest.kt"]
fixtures_needed: ["colibri2/", "mediajson/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/export/Exporter.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/export/ExporterEventHandler.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/Connect.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/PotentialPacketHandler.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/IqProcessingException.kt]]"
---

## Purpose

The conference-side manager for colibri2 media export connects. It owns one running `Exporter` per `connect` id, applies connect deltas (expire, create, update) with validate-then-apply semantics, and exposes the running exporters to the conference send loop as `PotentialPacketHandler`s.

## In the system

`Conference` constructs it with an `ExporterEventHandlerImpl` (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java:242, 336), `applyConnects` is the entry the colibri2 handler calls for `conference-modify.connects` (colibri2/Colibri2ConferenceHandler.kt:98; Conference.java:1438-1440), `stop` runs on conference expiry (Conference.java:782), and `getPacketHandlers` feeds the send loop (Conference.java:1413-1423). The connect wire semantics this implements are documented in [[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/Connect.kt]].

## Behavior notes

1. `applyConnects` is `@Synchronized` and rejects everything with `bad_request` once the conference's exporter is stopped, so a racing connect cannot start an exporter nothing would ever stop (ExporterWrapper.kt:91-95, 51-53).
2. Validation runs before any mutation (ExporterWrapper.kt:97-149): duplicate expires, multiple mentions of one id, `create=true` for a live id not expired in the same request, updates for unknown ids, and updates expired in the same request all throw `IqProcessingException(bad_request)` (ExporterWrapper.kt:103-149).
3. Only `exports` and `requests` may change on a running exporter. Any change to url, type, audio, headers, or ping is a `FeatureNotImplementedException` listing the offending parameter names; protocol and video are excluded because `validate` already rejects them (ExporterWrapper.kt:140-146, 189-194, 276-282).
4. `validate` accepts only audio `mediajson` connects: `connect.video` and any non-mediajson protocol are `FeatureNotImplementedException` (ExporterWrapper.kt:189-194).
5. Apply phase: expires first, then creates, then updates, so one delta can replace a connect (change its URL) by expiring and re-creating the same id (ExporterWrapper.kt:151-174).
6. `ConnectParams` normalizes the source lists with `sorted()`, so reordering alone is not an update (ExporterWrapper.kt:243-268).
7. `packetHandlers` is a cached `@Volatile` list recomputed only when the exporter set changes, so the per-packet path allocates nothing (ExporterWrapper.kt:66-75, 174). The send loop clones a packet only when it goes to more than one handler (ExporterWrapper.kt:66-69; Conference.java:1413-1423).
8. `createExporter` extracts HTTP headers, ping defaults (interval 10000 ms, timeout 3000 ms when enabled without values), and the export/request source lists, then starts the exporter (ExporterWrapper.kt:196-227).
9. `stop` is `@Synchronized`, sets `stopped`, stops and clears all exporters, and empties `packetHandlers` (ExporterWrapper.kt:177-187).
10. `exporters` is a `ConcurrentHashMap` because `debugState` iterates it from the REST thread without the lock (ExporterWrapper.kt:56-63, 229-235).

## Rust design

One `ExporterWrapper` struct in `crates/bridge::export`, owned by the conference actor. All `applyConnects` and `stop` calls become actor messages, which replaces `@Synchronized` with single-task ownership (docs/07 section 4 item 4). State: `HashMap<String, ExporterHandle>`, a `started` flag, a `stopped` flag, and the cached handler list per fact 7.

Error handling ports the two error kinds to the colibri2 error path: `bad_request` for the identity/delta violations of fact 2 and `FeatureNotImplementedException` for facts 3-4, so `conference-modify` failures keep the upstream stanza conditions (R-mx-009, docs/02 section 8).

The exporter factory stays a trait object so tests inject fakes, mirroring `exporterFactory` (ExporterWrapper.kt:34-35). The sorted-list normalization of fact 6 ports verbatim; it is wire-visible in whether an update triggers a `SourcesEvent`.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep the cached handler-list pattern (fact 7) as an `Arc<[ExporterHandle]>` swapped on change | Zero allocation on the per-packet send path when exporters are stable | low | Checklist item 1: `getPacketHandlers` runs per forwarded audio packet; upstream already caches it and the port must keep that (ExporterWrapper.kt:66-75) |

Control-plane operations run per `conference-modify`, not per packet; no other section 2 technique applies (docs/10-performance-playbook.md#5). At 10x scale the first break is exporter fan-out on the conference send loop, not this file.

## Tests and fixtures

Port `jvb/src/test/kotlin/org/jitsi/videobridge/export/ExporterWrapperTest.kt` (worklist `test_of` this file). It covers the delta semantics of facts 2-5 with a fake exporter factory. Fixtures: `colibri2/` `conference-modify` IQs with `connect` children covering create, update, expire, and the replace pair; reuse the `mediajson/` fixtures from the Exporter record. Risk medium per docs/11 section 3.1 rule 4: fixtures listed.

## Open questions

- None.
