---
id: jitsi-meet:resources/prosody-plugins/mod_firewall/definitions.lib.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_firewall/definitions.lib.lua
lang: lua
loc: 335
kind: source
priority: 1
target: xmpp
subsystem: xmpp.firewall.definitions
status: done
decision: port
risk: medium
requirements: [R-xs-024]
touchpoints: ["RATE throttles", "LIST backends (memory, http, file, pubsubitemid)"]
rust_crates: [reqwest, tokio, governor]
perf_items: 1
tests_to_port: []
fixtures_needed: ["firewall/rules/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_firewall/mod_firewall.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_firewall/conditions.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_firewall/actions.lib.lua]]"
---
## Purpose

Definition handler table for the firewall DSL. `%TYPE name: value` lines create the named objects that conditions and actions reference: host ZONEs, RATE throttles, LIST containers with four backends, PATTERN regexes, and SEARCH stanza paths (jitsi-meet:resources/prosody-plugins/mod_firewall/definitions.lib.lua:1-335).

## In the system

The engine dispatches `%` lines to `definition_handlers[TYPE]` and stores the object in `active_definitions` (mod_firewall.lua:381-411). Conditions and actions name these objects through the dependency system (`zone:NAME`, `globalthrottle:NAME`, `multithrottle:NAME`, `list:NAME`, `pattern:NAME`, `search:NAME`; mod_firewall.lua:190-264). The ZONE table carries a built-in `$local` zone with every local host (mod_firewall.lua:17-22).

## Behavior notes

1. `ZONE` parses a comma and space separated host list into a set (definitions.lib.lua:17-23).
2. `RATE rate (burst N) (entries N) (allow overflow)` produces two factories: `single` makes one throttle of `rate*burst` tokens per `burst` seconds, and `multi` makes a per-key throttle cache bounded by `entries` (default 1000, option `firewall_multirate_cache_limit`). When the cache is full and overflow is not allowed, new keys are denied and a warning logs (definitions.lib.lua:15, 26-63).
3. The `evict_only_unthrottled` callback intends to keep only fully-recovered throttles in the cache but always returns false, so every eviction is blocked; a full cache then denies all new keys (definitions.lib.lua:26-33; the callback contract reads the return as keep/drop, `unverified` beyond this reading).
4. `LIST memory` is a set, optionally bounded by `limit` through a cache-backed table (definitions.lib.lua:66-92).
5. `LIST http://...` (and `https`) polls the URL every `ttl` seconds (default 3600 plus jitter 0-60), parses entries with `pattern` (default line per entry), sends `If-None-Match` for ETag caching, and retries failures with backoff 60, 120, 300 s. Items may be hashed with `md5`, `sha1`, or `sha256` before lookup; `checkcert` controls TLS verification (definitions.lib.lua:94-155, 245).
6. `LIST file:` loads a local file once at startup, one item per line, deduplicated; `missing = ignore` skips absent files (definitions.lib.lua:157-190).
7. `LIST pubsubitemid:` subscribes through the pubsub subscription module and adds or removes item ids as pubsub events arrive; purge, delete, and unsubscribe empty the list (definitions.lib.lua:198-243).
8. `filter` normalizes list items before add, remove, and contains with a chain of `upper`, `lower`, hash functions, `prep` (JID preparation), `bare`, or the debug `log` passthrough (definitions.lib.lua:247-300).
9. `PATTERN` validates the Lua pattern once at definition time (definitions.lib.lua:323-329). `SEARCH` stores the stanza find path verbatim (definitions.lib.lua:331-333).

## Rust design

Port as the `Definitions` struct of the `xmpp::firewall` module: `zones: BTreeMap<String, ZoneSet>`, `rates: BTreeMap<String, RateDef>`, `lists: BTreeMap<String, FirewallList>`, `patterns`, `searches`. `RateDef` builds `governor` rate limiters for the single case and a bounded `DashMap` keyed limiter for the multi case with explicit deny-on-full (fact 2). `FirewallList` is an enum over the four backends; the http backend is a background `tokio` task with ETag and the retry ladder of fact 5, publishing a new `Arc<HashSet<String>>` per successful poll so lookups stay lock-free.

Do not port the eviction callback of fact 3 as written; implement proper LRU semantics with deny-when-full, and note the deviation in the code. The filter chain of fact 8 becomes a `Vec<Normalizer>` enum applied in one pass.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Http LIST publishes an immutable snapshot; lookups hash and probe one set | Lock-free contains on the per-stanza path | low | Checklist (docs/10-performance-playbook.md#5) item 3: upstream replaces `self.items` wholesale per poll (fact 5), which is already snapshot semantics; the port makes that explicit with `Arc` swap and keeps the per-item hash of fact 5 |

## Tests and fixtures

No upstream spec. Fixtures under `firewall/rules/`: a memory list with filter, a file list, a recorded http list exchange (ETag hit and miss), a RATE single and multi case including deny-on-full, and a pubsubitemid list driven by a fake pubsub service.

## Open questions

1. The exact eviction contract of `util.cache`'s evict callback (fact 3). Resolve by reading Prosody's `util.cache` when the port implements the bounded list; the fix direction (proper eviction) does not depend on it. resolved: Prosody's util.cache is in the clone (reference/prosody/util/cache.lua): evict fires with (key, value) on insertion overflow (LRU by default) — cite it when implementing the bounded list
2. Whether `pubsubitemid` ever does an initial fetch (the TODO at definitions.lib.lua:228 says no). Confirm before implementing; without it the list is empty until the first publish. resolved: confirmed by the code: pubsubitemid only fills on publish events (definitions.lib.lua:228 TODO states no initial fetch); the list starts empty
