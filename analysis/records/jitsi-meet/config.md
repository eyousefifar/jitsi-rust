---
id: jitsi-meet:config.js
repo: jitsi-meet
path: config.js
lang: js
loc: 2129
kind: source
priority: 2
target: xmpp
subsystem: client.config
status: done
decision: reference
risk: low
requirements: [R-xs-001, R-xs-006]
touchpoints: ["BOSH (http://jabber.org/protocol/httpbind)", "XMPP over WebSocket (RFC 7395)", "XEP-0199 ping", "visitors IQ (http://jitsi.org/protocol/visitors)"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[docker-jitsi-meet:web/rootfs/defaults/system-config.js]]"
  - "[[lib-jitsi-meet:modules/xmpp/XmppConnection.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:JitsiConnection.ts]]"
---

## Purpose

The stock client's default configuration object and its inline documentation (config.js:27 onward). Clients stay stock per the mission, so this file is a behavior reference: the key names, defaults, and comments here define what our server-side config must honor and what deployment templates must emit.

## In the system

Loaded by the web app before overrides; consumed by lib-jitsi-meet through `JitsiConnection`/`XmppConnection` (connection options: hosts, bosh, websocket) and by `JitsiConference` (bridgeChannel, channelLastN, p2p, visitors). The typed surface is `react/features/base/config/configType.ts` (grep-confirmed consumer of preferBosh).

## Behavior notes

1. Connection keys: `hosts.domain`, `hosts.muc`, optional `hosts.anonymousdomain`/`authdomain`/`focus`, `bosh`, `websocket`, `websocketKeepAliveUrl`, `preferBosh`, `focusUserJid`, `conferenceRequestUrl` (config.js:31-66). These are the endpoints and identities the `crates/xmpp` server must serve: BOSH at `/http-bind`, WS at `/xmpp-websocket`, focus at `focus.<domain>` by default.
2. `bridgeChannel` carries `ignoreDomain` (filter advertised colibri WS endpoints) and `preferSctp`, documented default false (config.js:68-80); the effective library default is true (lib-jitsi-meet:JitsiConference.ts:1736) — the comment is stale relative to the code.
3. `channelLastN: -1` (unlimited) and optional `startLastN` (config.js:576, 588): the default last-N the focus must accept in Colibri2 allocations.
4. `p2p` section controls the two-participant direct mode, including `enabled`, stun servers, and codec prefs (config.js:1175+). P2P happens client-to-client; our servers only carry the signaling.
5. `deploymentInfo` and `e2eping` are optional diagnostic/rate sections (config.js:1266, 1341); `deploymentInfo` also appears in the undocumented-settings list (config.js:1812).
6. `visitors` section exists client-side (hide count etc.) (config.js:1774-1781); the server-side visitor flow keys live in the focus and Prosody configs.
7. `websocketKeepAliveUrl` is documented at config.js:54, and `websocketKeepAlive`/`websocketKeepAliveUrl` are listed as undocumented lib-jitsi-meet settings at config.js:1840-1841.
8. Non-connection keys (UI features, recording, GIPHY, whiteboard, analytics) are pure client behavior (config.js:85-131, 412-450, 1980-2117) and irrelevant to the port except as stock-client ground truth.
9. When `enableJaaS` is true, three dial-in keys are appended with hardcoded conference-mapper URLs (config.js:2119-2127).

## Rust design

`decision: reference`: not ported. Two consumers in our code: (a) `crates/xmpp` must expose `/http-bind` and `/xmpp-websocket` and honor `focusUserJid`/`hosts.focus` addressing (R-xs-001); (b) `apps/` deployment templates must generate a compatible config.js with these key names. Add a conformance fixture that loads a rendered config.js and checks the endpoint keys.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Static client config. |

## Tests and fixtures

No upstream test. Fixture: a rendered default config.js plus one docker-style override, stored under `fixtures/xmpp/` for endpoint conformance checks.

## Open questions

- Which of `preferBosh`/`conferenceRequestUrl` our deployment templates should default to is a deployment decision; resolve when writing `apps/` templates.
