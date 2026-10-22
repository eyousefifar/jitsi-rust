---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/config/XmppClientConnectionConfig.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/config/XmppClientConnectionConfig.kt
lang: kt
loc: 99
kind: source
priority: 1
target: bridge
subsystem: control.config
status: done
decision: port
risk: low
requirements: [R-mx-009]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/xmpp/config/XmppClientConnectionConfigTest.kt"]
fixtures_needed: ["config/xmpp-client.yaml"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/XmppConnection.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/MucPublisher.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/config/XmppClientConnectionConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/Smack.kt]]"
---

## Purpose

Config for the bridge's XMPP client connections: the list of brewery MUC client configs, presence interval, stats filtering (enabled + whitelist), and the Smack JID cache size (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/config/XmppClientConnectionConfig.kt:27-68).

## In the system

`XmppConnection.start` consumes `clientConfigs` (XmppConnection.kt:78); `Main` passes `presenceInterval` to `MucPublisher` (Main.kt:119-120); `MucPublisher` reads `statsFilterEnabled`/`statsWhitelist` (MucPublisher.kt:51-54); `Smack.initialize` reads `jidCacheSize` (Smack.kt:36). Per-client fields (hostname, port, domain, username, password, muc jids, iqHandlerMode, ...) live in the upstream `MucClientConfiguration`, not here.

## Behavior notes

1. `clientConfigs` accepts two forms: the legacy map `org.jitsi.videobridge.xmpp.user.*` (all string properties, `loadFromMap`) and the new table `videobridge.apis.xmpp-client.configs` (each entry a sub-object; non-objects throw) (XmppClientConnectionConfig.kt:28-43, 85-99). New-form entries that are not "complete" are silently dropped (41).
2. The legacy form throws `NotFound` when empty, which lets metaconfig fall through to the new key (35).
3. The bridge defaults every client to IQ handler mode `sync` unless config overrides it (76-83). This choice serializes IQ handling per client and is why colibri2 needed its own async queue (see XmppConnection fact 4).
4. `presenceInterval`, `statsFilterEnabled`, `statsWhitelist`, `jidCacheSize` are new-config-only (45-68).

## Rust design

A `XmppClientConnectionConfig` struct in the layered config port: `clients: Vec<MucClientConfig>` (each with the upstream property names so `colibri`-style configs port verbatim), `presence_interval`, `stats_filter { enabled, whitelist }`, and `jid_cache_size` (accepted, ignored — see the Smack record). Preserve the two-form loading rule and the sync-mode default; the async/sync IQ handler mode maps onto whether a client's IQs are answered inline or queued (keep `sync` default for parity).

## Performance opportunities

none applies. Startup-only config.

## Tests and fixtures

Port `jvb/src/test/kotlin/org/jitsi/videobridge/xmpp/config/XmppClientConnectionConfigTest.kt`. Fixture `config/xmpp-client.yaml` covering: legacy map form, new table form, incomplete-entry dropping, and the sync default.

## Open questions

none.
