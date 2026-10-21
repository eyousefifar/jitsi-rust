---
id: lib-jitsi-meet:modules/xmpp/strophe.logger.ts
repo: lib-jitsi-meet
path: modules/xmpp/strophe.logger.ts
lang: ts
loc: 55
kind: source
priority: 0
target: client
subsystem: client.xmpp
status: done
decision: drop
risk: low
requirements: [R-cl-002]
touchpoints: []
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
---

## Purpose

`StropheLogger` is a connection plugin that hooks Strophe's `rawInput`/`rawOutput` and appends `[timestamp, 'incoming'|'outgoing', stanza]` entries to an in-memory array for later download (lib-jitsi-meet:modules/xmpp/strophe.logger.ts:27-47).

## In the system

Registered as the `logger` Strophe connection plugin by `initStropheLogger()` at startup (strophe.logger.ts:53-55; lib-jitsi-meet:modules/xmpp/xmpp.ts:206-214). xmpp.ts exposes the captured array as the connection's log buffer (xmpp.ts:1258), which support flows download.

## Behavior notes

1. `init` installs `logIncoming` and `logOutgoing` as `connection.rawInput`/`rawOutput`, so every stanza string or element passes through here (strophe.logger.ts:27-31).
2. Entries keep the raw stanza as-is; there is no redaction of tokens or bodies in this plugin (strophe.logger.ts:37-47).
3. The array grows without bound for the life of the connection (strophe.logger.ts:20, 38-47).

## Rust design

Drop. Client-side diagnostics only; nothing for the Rust servers. If the client workstream keeps an equivalent, gate it behind a debug flag and redact before storage.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): the cost is one array push plus a `Date.now()` per stanza, on both directions of the signaling socket; no locks, no syscalls. At 10x scale (long-lived calls with heavy MUC traffic) the unbounded array is a slow memory leak.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Bound the log to a ring buffer (last N stanzas) and skip entries when the plugin is disabled (strophe.logger.ts:20, 38-47) | Constant memory; removes per-stanza string retention | low | Checklist item 1: retention of every stanza is pure waste when nobody downloads the log. Wire-invisible. Client-only (Nitro era), keep a JS fallback [R-cl-002]. |

## Tests and fixtures

None to port (decision `drop`).

## Open questions

none.
