---
id: docker-jitsi-meet:web/rootfs/defaults/system-config.js
repo: docker-jitsi-meet
path: web/rootfs/defaults/system-config.js
lang: js
loc: 70
kind: source
priority: 2
target: shared
subsystem: deployment.web
status: done
decision: reference
risk: low
requirements: [R-xs-001]
touchpoints: ["BOSH (http://jabber.org/protocol/httpbind)", "XMPP over WebSocket (RFC 7395)"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-meet:config.js]]"
  - "[[docker-jitsi-meet:web/rootfs/defaults/settings-config.js]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
---

## Purpose

A Go template that generates the deployment-mandatory part of the client `config` object: XMPP domains, BOSH and WebSocket URLs, and the bridge-channel preference (system-config.js:16-70). It runs before the stock `config.js` so operators only set environment variables.

## In the system

Rendered into the web container at deploy time; the client loads it ahead of `jitsi-meet:config.js`, whose matching keys it overrides. Consumed by lib-jitsi-meet's connection setup (`hosts`, `bosh`, `websocket`) and by the colibri channel choice (`bridgeChannel.preferSctp`, read at lib-jitsi-meet:JitsiConference.ts:1736).

## Behavior notes

1. `hosts.domain` = `XMPP_DOMAIN` (default `meet.jitsi`); `hosts.muc` is `<muc-prefix>.<subdomain>.<domain>` when subdomains are on, else `XMPP_MUC_DOMAIN` (system-config.js:19-33). The subdomain is lowercased with dots replaced by underscores and a trailing dot kept (27-29).
2. With auth on: `hosts.anonymousdomain` = guest domain when `ENABLE_GUESTS`, `hosts.authdomain` = main domain when `ENABLE_AUTH_DOMAIN` (35-44).
3. `config.bosh` is a relative `/http-bind` path when `BOSH_RELATIVE`, else an absolute `https://<PUBLIC_URL_DOMAIN>/...` URL; both respect the subdirectory prefix (46-58).
4. `config.websocket` = `wss://<PUBLIC_URL_DOMAIN>/[subdir/]xmpp-websocket` when `ENABLE_XMPP_WEBSOCKET` (default on) (60-66).
5. `bridgeChannel.preferSctp` comes from `JVB_PREFER_SCTP`, default `1` = true (13, 68-70). Note the drift: the stock `config.js` comment documents the default as false (config.js:76-79) while lib-jitsi-meet actually defaults to true (`?? true`, JitsiConference.ts:1736); docker's default true matches the library behavior.
6. A custom `WEB_CONFIG_PREFIX` replaces the leading comment; `\n` escapes split into lines (1, 15).

## Rust design

`decision: reference`: this is deployment tooling, not ported code. Our `apps/` deployment templates must emit the same config keys with the same values; the key names and defaults above are the contract.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Static template rendered once at container start. |

## Tests and fixtures

No upstream test. A template-render test in the deployment workspace can assert the five keys for a default env and an auth+subdomain env.

## Open questions

none
