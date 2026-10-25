---
id: jitsi-meet:resources/prosody-plugins/mod_firewall/conditions.lib.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_firewall/conditions.lib.lua
lang: lua
loc: 384
kind: source
priority: 1
target: xmpp
subsystem: xmpp.firewall.conditions
status: done
decision: port
risk: high
requirements: [R-xs-024]
touchpoints: ["stanza to/from/type/name attributes", "roster subscription state", "user roles and admins"]
rust_crates: [regex, governor]
perf_items: 1
tests_to_port: []
fixtures_needed: ["firewall/rules/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_firewall/marks.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_firewall/mod_firewall.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_firewall/actions.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_firewall/definitions.lib.lua]]"
---
## Purpose

Condition handler table for the firewall DSL. Each handler turns one `CONDITION: arg` line into Lua predicate code plus a dependency list. This file defines the full condition vocabulary of the rule language (jitsi-meet:resources/prosody-plugins/mod_firewall/conditions.lib.lua:1-384).

## In the system

The engine calls `condition_handlers[CONDITION]` during parsing and embeds the returned code in the chain handler (mod_firewall.lua:451-460). Dependencies name entries of the engine's `available_deps` table, which generate the pre-split JID locals, roster lookups, zone sets, throttles, lists, searches, patterns, and tokens the predicates read (mod_firewall.lua:159-267).

## Behavior notes

1. JID matching (`TO`, `FROM`) splits the match JID once and compares node, host, and optional resource parts; each part is exact, absent-check, `<regex>` anchored, or `*` any (conditions.lib.lua:31-68). Wildcard equivalents: `*` to `.*`, `?` to `.` (line 29).
2. `FROM_FULL_JID` is true when the sender has a resource; `TO_FULL_JID` checks the target against the live full-session table (conditions.lib.lua:70-72, 329-331).
3. `TO_EXACTLY` and `FROM_EXACTLY` compare the raw attribute string and support meta interpolation (conditions.lib.lua:74-82). `TO_SELF` is `stanza.attr.to == nil` and deliberately bypasses the defaulting `to` local (lines 84-87).
4. `TYPE` defaults: a message without type counts as `normal`, a presence without type as `available`, before comparing to the comma, space, or pipe separated list (conditions.lib.lua:89-92).
5. `ENTERING zone` and `LEAVING zone` are directional: the named side must be in the zone set (checked as host, full JID, and bare JID keys) and the other side must not (conditions.lib.lua:94-113).
6. Roster conditions: `IN_ROSTER` (deprecated arg), `IN_ROSTER_GROUP`, `SUBSCRIBED`, and `PENDING_SUBSCRIPTION_FROM_SENDER` read the recipient's roster entry for the sender's bare JID (conditions.lib.lua:116-133).
7. `PAYLOAD ns` checks any child with that namespace (conditions.lib.lua:135-137). `INSPECT path` without `=` tests existence; with `=` it compares the found value exactly (`=`), as literal substring (`/=`), or as Lua pattern (`~=`); the path must return text (`#` suffix) or an attribute (`@name`) for comparisons (conditions.lib.lua:139-162).
8. Group conditions call the `groups` module: `FROM_GROUP`, `TO_GROUP`, and `CROSSING_GROUPS` (true when sender and recipient share none of the named groups) (conditions.lib.lua:164-180).
9. Admin and role conditions: `FROM_ADMIN`/`TO_ADMIN[_OF]` are deprecated wrappers over `is_admin`; `FROM_ROLE`/`TO_ROLE` compare `get_jid_role` against a role name; `MAY` calls `module:may(permission, event)` (conditions.lib.lua:183-213).
10. `TIME` compares server-local wall time; `am`/`pm` and inclusive start, exclusive end semantics as recorded. `DAY` is a **vendored bug**: it declares dep `time:day` = day-of-month 1-31 (conditions.lib.lua:256) but compares weekday numbers sun=0, mon=2 ... sat=7 (table at :215, no 1) — i.e. day names select by day-of-month, so `monday` matches the 2nd/9th/etc. Port decision: implement true weekday matching and record the deviation (conditions.lib.lua:250-256, 215).
11. `LIMIT name` polls a global throttle; `LIMIT name on expr` polls a per-key throttle keyed by the meta-expanded expression (conditions.lib.lua:275-292).
12. `ORIGIN_MARKED` reads the per-session `firewall_marked_<name>` stamp, optionally with a freshness window in seconds; `USER_MARKED` reads the persistent `session.firewall_marks.<name>` (conditions.lib.lua:294-322).
13. List and scan conditions: `CHECK_LIST list contains expr` with meta expansion; `SCAN search for pattern in list` tokenizes a search result by a pattern and tests set membership in a list; `COUNT pattern in search op N` counts matches with one of `>`, `<`, `=`, `<=`, `>=` (conditions.lib.lua:334-382).

## Rust design

Port as the `Condition` enum of the `xmpp::firewall` module (see the `mod_firewall.lua` record). Each variant pre-binds its inputs at rule load: `To(VarJid)` where `VarJid` is a memoized split-JID view on the stanza context, `ZoneMembership { zone: Arc<ZoneSet>, side: Side }`, `Inspect { path: FindPath, cmp: Option<Compare> }`, `Limit { throttle: Arc<Throttle>, key: Option<MetaExpr> }`, and so on. Lua patterns become `regex::Regex` at load; a pattern the regex engine cannot express fails rule loading with the line number, never silently mis-matches.

Semantics to keep exact: the TYPE defaults of fact 4, the zone three-key check of fact 5, the time boundary rule of fact 10, and the LIMIT keying of fact 11.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Evaluate the cheapest conditions first and hoist subexpression results across rules of a chain at load | Short-circuit skips regex and list probes; repeated conditions evaluate once | low | Checklist (docs/10-performance-playbook.md#5) item 1: upstream dedups repeated condition code per chain (mod_firewall.lua:489-513). The port keeps that and orders pure predicates before side-effect-free but costly ones only when the rewrite preserves verdict order; rules stay ordered, so this applies within one rule's AND list |

## Tests and fixtures

No upstream spec. Port with the golden-rule fixtures of the engine record under `firewall/rules/`: one case per condition group above, each with input stanza and expected verdict.

## Open questions

1. Lua pattern to regex parity for character classes and `%b` balanced matches (INSPECT `~=`). Resolve with a translation table and a documented reject list at load time. blocked: Lua-pattern-to-regex translation table + reject list is port work, not a question — resolve when implementing INSPECT at the xmpp crate firewall module
