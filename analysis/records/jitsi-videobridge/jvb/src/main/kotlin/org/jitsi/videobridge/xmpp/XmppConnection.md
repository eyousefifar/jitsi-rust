---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/XmppConnection.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/XmppConnection.kt
lang: kt
loc: 345
kind: source
priority: 1
target: bridge
subsystem: control.bootstrap
status: done
decision: port
risk: medium
requirements: [R-mx-009, R-mx-010]
touchpoints: ["conference-modify@jitsi:colibri2", "health-check IQ", "colibri stats IQ", "graceful shutdown", "forceful shutdown", "version IQ"]
rust_crates: [tokio, tracing, serde_json]
perf_items: 1
tests_to_port: []
fixtures_needed: ["xmpp/colibri-modify-iq.xml", "xmpp/health-check-iq.xml"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/config/XmppClientConnectionConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/Smack.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/MucPublisher.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/VideobridgeStatisticsShim.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/XmppConnection.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/health/JvbHealthChecker.kt]]"
---

## Purpose

The bridge's brewery XMPP client facade. It owns a `MucClientManager` (one XMPP user connection plus joined MUCs per configured client), registers the IQs the bridge answers, dispatches them to the `EventHandler` (the videobridge), and exposes presence-extension publication for stats (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/XmppConnection.kt:44-105). The actual XMPP/MUC/reconnect machinery lives in the `jitsi-xmpp-muc-client` library, upstream of this tree.

## In the system

`Main` creates and starts it (Main.kt:105); `Videobridge` installs the event handler (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java:110, 119, 546-549) and implements `handleColibriRequest` (Videobridge.java:340). `MucPublisher` pushes stats presence through `setPresenceExtension` (MucPublisher.kt:58). Clients are configured from `XmppClientConnectionConfig` at start (XmppConnection.kt:78) and can be added/removed at runtime over REST (126-201). Metrics consumers: the statistics shim reads its four gauges (VideobridgeStatisticsShim.kt:229-232) and `Debug.java` reads `getStatsJson`.

## Behavior notes

1. `start` is idempotent (`running` CAS). It registers IQ handlers — health-check, version, forceful/graceful shutdown, and colibri2 `conference-modify` (the last with `first=false`, i.e. not handling IQ *results*) — sets the IQ listener, a connection-state listener that counts `xmppDisconnects`, then adds every configured MUC client and a periodic metrics task (XmppConnection.kt:59-83).
2. `handleIq` answers only `get`/`set` requests; results and errors return null (206-222). Colibri2 requests skip debug logging (conference-level logging owns them, 210-213).
3. Sync IQs (version, health) are wrapped in `measureDelay`, which records into `DelayStats` with thresholds `0,5,50,100,1000,MAX` and warns over 100 ms (266-275, 313-318).
4. `conference-modify` is async by design: `handleIqRequest` wraps the IQ in a `ColibriRequest` carrying total/processing `DelayStats` and a send callback, hands it to `eventHandler.colibriRequestReceived`, and returns null (no immediate response) (235-244, 283-303). The callback applies `setResponseTo` (swap from/to, copy stanza id) and sends through the originating `MucClient` (238-241, 260-264).
5. Without an event handler, every IQ gets `service-unavailable` (225-229). Unsupported IQ types also get `service-unavailable` with the child element name (250-254).
6. `addMucClient` (REST): rejects invalid/missing `id` and incomplete configs; if a client with the same id exists, it is replaced only when hostname/port/domain/username differ, otherwise the request is ignored as a no-op (126-165, 162-165).
7. MUC/presence: `setPresenceExtension` replaces same-element extensions on presence for all clients (98-105, delegated to the manager). `getMucClientIds`/`removeMucClient` are the REST management surface (171-201).
8. Metrics: four long gauges (`muc_clients_configured`, `muc_clients_connected`, `mucs_connected`, `mucs_joined` — note the gauge named `mucs_connected` holds the configured count, an upstream naming quirk) updated by the periodic task (91-96, 320-335).
9. `getStatsJson` exposes the four delay histograms under `colibri`, `colibri_processing`, `health`, `version` (337-343).

## Rust design

One `XmppConnection` actor per bridge, backed by the `crates/xmpp` client (tokio + a minimal XMPP client state machine; docs/07 section 3). It manages N configured client connections, each joining its MUCs, with reconnect semantics ported from the upstream `mucclient` library (that library is upstream-of-tree; its reconnect behavior is cited as unverified here and must be specified in the `crates/xmpp` design). The IQ surface becomes an enum `BridgeIq` (health, version, shutdown x2, conference-modify) decoded by the Smack-record provider table. Dispatch mirrors fact 4: colibri requests go to a bounded mpsc consumed by the colibri handler task; the response callback becomes a `oneshot`-free closure holding the client connection handle and the request ids. Sync IQs answer inline on the connection task but must not block it — they delegate to the videobridge handle and cap work (the 100 ms warning is the upstream signal that blocking is a known hazard). Runtime add/remove of clients arrives over the REST API as commands on the same actor.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep the colibri request path as queue + async handler (as upstream does) with a bounded channel sized from config | Backpressure on join storms; IQ delay histograms stay meaningful | low | Checklist 3: the async split already exists upstream (facts 3-4); the port must not regress it to synchronous handling (docs/10#2 S3) |

Join storms (docs/10 gate M5: 500 joins/s) hit this file first; what breaks first is the MUC presence fan-out, owned by the upstream mucclient library. No other techniques apply: no media path.

## Tests and fixtures

No upstream unit test targets this class directly (`jvb/src/test/.../xmpp/` holds only `config/`). Acceptance: unit tests with a fake MUC client covering the IQ dispatch table (facts 2-5), the add/remove idempotence rules (fact 6), and delay-stat binning. Fixtures: `xmpp/colibri-modify-iq.xml` and `xmpp/health-check-iq.xml` for parse/response round-trips; the brewery presence fixture lives with MucPublisher.

## Open questions

1. The upstream `jitsi-xmpp-muc-client` library (MucClient/MucClientManager semantics: reconnect backoff, IQ handler mode sync vs async, presence handling) is not in `reference/`. Its behavior is cited as unverified; the `crates/xmpp` design must either clone it into the corpus or re-derive from Prosody-side expectations. Resolve by adding the repo to the corpus.
2. Whether the stats IQ (`ColibriStatsIq`) is answered here or only in REST — the shim record's open question 1. Resolve with a grep for `ColibriStatsIq` handling during the colibri2 second pass.
