---
id: jitsi-meet:resources/prosody-plugins/mod_jiconop.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_jiconop.lua
lang: lua
loc: 72
kind: source
priority: 1
target: xmpp
subsystem: xmpp.disco
status: done
decision: port
risk: low
requirements: [R-xs-005, R-xs-004]
touchpoints: ["disco#info query (http://jabber.org/protocol/disco#info)", "host-disco-info-node event", "resource-bind event", "server identity shard/region/release"]
rust_crates: [tracing]
perf_items: 1
tests_to_port: ["tests/prosody/mod_jiconop_spec.js"]
fixtures_needed: ["disco/jiconop/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_lobby_rooms.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_breakout_rooms.lua]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
---
## Purpose

Jitsi connection optimization. Right after resource bind, the server pushes one message carrying a disco#info query to the client. The client learns server identities (shard, region, release) and the lobby and breakout-room features without four round trips (jitsi-meet:resources/prosody-plugins/mod_jiconop.lua:4-6).

## In the system

The module loads on the main virtual host. `resource-bind` fires when the client has a resource (mod_jiconop.lua:32-33). The disco query builds from the main host's registered identities through `get_host_items` (lines 40-47). The lobby MUC component answers the `host-disco-info-node` event for node `lobbyrooms` — `mod_muc_lobby_rooms.lua` implements that node — and the breakout component answers node `breakout_rooms` (mod_jiconop.lua:54-64). The client attaches a system-message handler after connect and parses the pushed `query` (lib-jitsi-meet:modules/xmpp/xmpp.ts:810, 831-840).

## Behavior notes

1. Optional config adds one disco identity each: `server/shard` from `shard_name`, `server/region` from `region_name`, `server/release` from `release_number` (jitsi-meet:resources/prosody-plugins/mod_jiconop.lua:14-27).
2. The disco query is built once and cached; identity dedup keys on `category\0type` (jitsi-meet:resources/prosody-plugins/mod_jiconop.lua:29, 38-50).
3. The lobby node query always fires, even without a `lobby_muc` option value (it fires on nil, the event simply has no handler when the component is absent) (jitsi-meet:resources/prosody-plugins/mod_jiconop.lua:54-57).
4. The breakout node query fires only when `breakout_rooms_muc` is set (jitsi-meet:resources/prosody-plugins/mod_jiconop.lua:59-64).
5. The push is a message from the host to the bound full JID containing the query child (jitsi-meet:resources/prosody-plugins/mod_jiconop.lua:66-71).
6. The module depends on `external_services` at load but never uses the handle in the current code; the dependency keeps the XEP-0215 service module loaded (jitsi-meet:resources/prosody-plugins/mod_jiconop.lua:2).

## Rust design

Port as a bind-completion hook in the `xmpp` crate's c2s session setup (R-xs-005, R-xs-004). Types: `JiconopPush { query_cache: OnceLock<Arc<DiscoInfo>> }`; the builder composes identities from the disco registry plus the lobby and breakout node contributions through the same typed event. On `ResourceBound`, clone the cached `Arc` into a message stanza and send. Registry contents are static per deployment, so one build per process is correct.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Build the disco query once and share it as an immutable buffer, serialized once | One XML encode per process; bind storms clone a byte slice | low | Checklist (docs/10-performance-playbook.md#5) item 5: at the 500 joins/s gate the push runs per bind; upstream caches the query stanza (fact 2) and the port caches the encoded form since the payload is static per deployment |

## Tests and fixtures

Port `tests/prosody/mod_jiconop_spec.js`. Fixtures under `disco/jiconop/`: the pushed message after bind with identity set, the lobbyrooms node feature, and the breakout_rooms node feature.

## Open questions

1. Whether the `external_services` dependency of fact 6 is historical (an older version pushed TURN services here too) or load-order-critical. Resolve by checking docker-jitsi-meet config comments during the XEP-0215 pass. blocked: external_services dependency history — resolve from docker-jitsi-meet config comments at the push-port
