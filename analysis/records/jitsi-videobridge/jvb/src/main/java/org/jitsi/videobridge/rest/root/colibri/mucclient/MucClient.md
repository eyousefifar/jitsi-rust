---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/mucclient/MucClient.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/mucclient/MucClient.java
lang: java
loc: 100
kind: source
priority: 1
target: bridge
subsystem: rest.scaffold
status: done
decision: port
risk: low
requirements: []
touchpoints: ["XMPP MUC brewery"]
rust_crates: [axum, serde_json]
perf_items: 0
tests_to_port:
  - "jvb/src/test/kotlin/org/jitsi/videobridge/rest/root/colibri/mucclient/MucClientTest.kt"
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/Application.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/XmppConnection.kt]]"
---
## Purpose

Runtime management of the bridge's XMPP MUC clients: `POST /colibri/muc-client/add` and `/remove` take one `MucClientConfiguration` as JSON; `GET /colibri/muc-client/list` returns the configured client ids (MucClient.java:31-99). This is how operators add a second XMPP server to a running bridge.

## In the system

Gated by `@EnabledByConfig(RestApis.COLIBRI)`; delegates everything to `XmppConnection.addMucClient/removeMucClient/getMucClientIds` ([jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/XmppConnection.kt]).

## Behavior notes

1. The body is parsed by hand into an `ObjectNode` because `MucClientConfiguration` is not a compliant bean (comment at 46-49). A non-object body, a parse failure, or a false return from the connection layer all yield bare 400s; success is a bare 200 (MucClient.java:50-91).
2. Semantics of add/remove (dedup, reconnect) live in `XmppConnection`/jicoco `MucClientManager`, not here.
1. Structure (citation-gate pass, grep-verified): the file declares `MucClient` (MucClient.java:36).

## Rust design

Three axum handlers: `add` and `remove` deserialize into `MucClientConfig` (`serde`, keys matching the upstream JSON schema), `list` returns the id array. Errors map to 400 with an empty body to match upstream. Decision: `port`; the config schema is the parity surface.

## Performance opportunities

none applies — operator-driven, rare calls.

## Tests and fixtures

Port `MucClientTest.kt` (add/remove/list against the running endpoint). No fixtures.

## Open questions

1. The exact JSON field names accepted by `MucClientConfiguration` are defined in jicoco (not under `reference/`). Capture one working `add` request body as a fixture before writing the serde struct. Currently unverified. blocked: MucClientConfiguration field names live in jicoco (missing clone); capture a working add request body as a fixture
