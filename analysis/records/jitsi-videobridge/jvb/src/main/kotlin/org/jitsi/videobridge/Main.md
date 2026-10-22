---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt
lang: kt
kind: source
loc: 274
priority: 1
target: bridge
subsystem: control.bootstrap
status: done
decision: port
risk: medium
requirements: [R-ar-003, R-mx-010]
touchpoints: [RTP]
rust_crates: [tokio, tracing, signal-hook]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/MucPublisher.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/VideobridgeExpireThread.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ice/Harvesters.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/TaskPools.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/ByteBufferPool.java]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/BufferPool.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BufferPool.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/XmppConnection.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketService.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/health/JvbHealthChecker.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/Metrics.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/VideobridgePeriodicMetrics.kt]]"
---

## Purpose

The `main()` of the bridge binary. It runs startup in a fixed order: config and metrics setup, ICE port bind, buffer pool wiring, XMPP connect, then the Videobridge, expire thread, health checker, and the two HTTP servers. It blocks until shutdown and tears everything down in reverse order.

## In the system

`main()` is the only entry point (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt:57). It constructs `XmppConnection`, `ShutdownServiceImpl`, `Videobridge` (which starts the health checker in its constructor, Videobridge.java:110-125), and `VideobridgeExpireThread` (Main.kt:105-113). The `setupBufferPools()` function at Main.kt:259-274 is the cited installer for the three library buffer pools; the rtp and nlj BufferPool records depend on it.

## Behavior notes

1. `main()` installs a default uncaught-exception handler that logs the thread and exception (Main.kt:60-62).
2. Startup order: metaconfig logger, system property defaults, Jetty log backend, `Metrics.start()`, config reload, ulimit print, ice4j start, buffer pools, `Harvesters.init()` (binds the main ICE port), Smack init, packet-queue statistics default (Main.kt:64-93).
3. `setSystemPropertyDefaults` copies legacy `org.ice4j.*` properties from `JitsiConfig.SipCommunicatorProps` into JVM system properties, but only for keys the user did not set (Main.kt:219-242).
4. ice4j start sets `AbstractUdpListener.USE_PUSH_API = true` and initializes the mapping harvesters on a background thread, because AWS and STUN harvesters can be slow (Main.kt:244-252).
5. `setupBufferPools` points the `rtp`, `nlj`, and ice4j buffer pools at the jvb global `ByteBufferPool`, and sets the packet headroom constants `BYTES_TO_LEAVE_AT_START_OF_PACKET` and `BYTES_TO_LEAVE_AT_END_OF_PACKET` on the UDP listener (Main.kt:259-274). The `ByteBufferPool` holds three partitioned pools sized 220, 775, and 1500 bytes (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/ByteBufferPool.java:45-62).
6. The DTLS cipher suites are read early so a config error exits with code 78, the systemd "configuration error" code (Main.kt:95-103).
7. Construction order after media init: `XmppConnection.start()`, `Videobridge` (which creates `JvbLoadManager`, sets the XMPP event handler, and starts `JvbHealthChecker`, Videobridge.java:110-125), `VideobridgeExpireThread.start()`, a periodic `VideobridgePeriodicMetrics.update` task, and `MucPublisher` on the scheduled pool (Main.kt:105-122).
8. The public HTTP server (`videobridge.http-servers.public`) hosts the colibri WebSocket via `ColibriWebSocketService`; it is optional and skipped when disabled (Main.kt:124-140).
9. The private HTTP server (`videobridge.http-servers.private`) hosts the Jersey REST `Application` with CORS, for `/colibri/*` control and stats endpoints (Main.kt:142-165). [R-mx-010]
10. Signal handlers for TERM, HUP, and INT set `exitStatus = signal.number + 128` and call `shutdownService.beginShutdown()`; unknown signals are logged and ignored (Main.kt:169-182).
11. `main()` blocks on `shutdownService.waitForShutdown()`, then stops components in order: health checker, presence publisher, XMPP connection, both HTTP servers, expire thread, videobridge, ice4j harvesters, metrics, and finally `shutdownNow` on the scheduled, CPU, and IO pools (Main.kt:184-207). The three pools are a cached thread pool, a fixed pool, and a single-thread scheduler (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/TaskPools.java:32-46).

## Rust design

The port is a `main` in the bridge application crate on tokio. Startup order mirrors facts 2-9: load config, init tracing and metrics, bind the single UDP port before spawning endpoint tasks, wire the buffer pool (one pool module replaces the three upstream indirections; the port has no other crates to wire, so `setupBufferPools` collapses to pool construction with the same 220/775/1500 sizing classes and headroom rules), then start the XMPP task, the bridge actor, the expire thread task, and the HTTP servers.

Shutdown replaces the JVM signal handlers and `ShutdownService` with `tokio::signal` for TERM/INT/HUP and a `CancellationToken` fan-out. The exit code keeps the `signal + 128` convention for OS parity. Teardown order matches fact 11 so connections close before pools drop.

The port has no system properties. Legacy `org.ice4j.*` properties (fact 3) become plain config keys read directly; this is safe because only this bootstrap ever reads them at startup.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Bind the UDP port before any expensive init (mapping harvesters, XMPP), so rebind failures fail fast and the socket queue stays empty at start | Startup latency; no steady-state gain | low | Checklist item 4: one bind syscall at start; ordering is free. Mirrors fact 2 |
| Keep the three sizing classes and per-class free lists of the upstream pool (ByteBufferPool.java:45-62) instead of one global pool | Fewer oversized copies; better cache locality | low | Checklist item 1: steady-state allocation must stay pooled (R-ar-003); sizing classes cut memory waste per packet |

No other section 2 techniques apply: this file runs once per process, not per packet.

## Tests and fixtures

No upstream test file targets `Main.kt` (grep of `jvb/src/test` shows no MainTest; unverified for integration harnesses). The port gets a smoke test: start the bridge binary against a loopback config, assert the UDP port binds and `/about/health` answers, then send SIGTERM and assert exit code 143. Fixture: a minimal `reference.conf`-shaped config file. Risk medium per docs/11 section 3.1 rule 4 requires a fixture; this smoke fixture is it.

## Open questions

- Whether `USE_PUSH_API = true` (fact 4) changes ice4j socket behavior the Rust single-port listener must replicate, or only selects a newer ice4j API. Resolve when porting the ICE layer against `reference/` ice4j sources, if available.
