---
id: jitsi-meet:resources/prosody-plugins/mod_firewall/marks.lib.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_firewall/marks.lib.lua
lang: lua
loc: 35
kind: source
priority: 1
target: xmpp
subsystem: xmpp.firewall.marks
status: done
decision: port
risk: low
requirements: [R-xs-024]
touchpoints: ["firewall/marked/user event", "firewall/unmarked/user event"]
rust_crates: [tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: ["firewall/rules/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_firewall/mod_firewall.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_firewall/conditions.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_firewall/actions.lib.lua]]"
---

## Purpose

Persistent user marks for the firewall DSL. It answers the `firewall/marked/user` and `firewall/unmarked/user` events by updating the in-memory user session and the `firewall_marks` key-value store (jitsi-meet:resources/prosody-plugins/mod_firewall/marks.lib.lua:1-35).

## In the system

`MARK_USER` and `UNMARK_USER` actions fire the two events (actions.lib.lua:222-246). `USER_MARKED` conditions read `session.firewall_marks.<name>`, which this module loads and caches on the user object (conditions.lib.lua:308-322). The module loads when the option `firewall_experimental_user_marks` is true, the default (mod_firewall.lua:319-321).

## Behavior notes

1. The mark event handler looks up the online user session by username, creates `user.firewall_marks` from storage on first use, sets `marks[name] = timestamp`, and writes the timestamp to the `firewall_marks` map store (jitsi-meet:resources/prosody-plugins/mod_firewall/marks.lib.lua:6-22).
2. The unmark handler clears the in-memory entry and stores nil for the key (marks.lib.lua:24-35).
3. Storage failures log an error but the in-memory update still applies (marks.lib.lua:17-20, 29-32).
4. Both handlers run at priority -1 (marks.lib.lua:6, 24).

## Rust design

Port as `MarkStore` in the `xmpp::firewall` module: `DashMap<Username, Arc<Mutex<HashMap<String, i64>>>>` as the online cache backed by the server's key-value storage port, with the same map-store shape (`user`, `mark`, `timestamp`). The `USER_MARKED` condition reads the cached map; the load-on-first-use path of fact 1 becomes a `get_or_load` on the cache.

## Performance opportunities

none applies. Marks fire on abuse-control actions, which are rare by design.

## Tests and fixtures

No upstream spec. Fixture: a mark event followed by a `USER_MARKED` condition hit for a fresh session, asserting the storage round-trip.

## Open questions

none.
