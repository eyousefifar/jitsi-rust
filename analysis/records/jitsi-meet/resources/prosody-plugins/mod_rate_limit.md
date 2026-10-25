---
id: jitsi-meet:resources/prosody-plugins/mod_rate_limit.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_rate_limit.lua
lang: lua
loc: 257
kind: source
priority: 1
target: xmpp
subsystem: xmpp.rate-limit
status: done
decision: port
risk: medium
requirements: [R-xs-024, R-xs-001]
touchpoints: ["XMPP stream error policy-violation", "per-IP login throttle", "per-session stanza throttles"]
rust_crates: [tokio, tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: ["xmpp/rate-limit/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_s2s_whitelist.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_rate_limit.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/visitors.cfg.lua]]]]"
---
## Purpose

Connection-level abuse control. It rate limits session creation per client IP and per-session presence, iq, and message rates. Offending sessions get their read bandwidth throttled for a timeout window; a session that keeps violating while throttled is closed with a `policy-violation` stream error (jitsi-meet:resources/prosody-plugins/mod_rate_limit.lua:1-3, 160-182).

## In the system

This is Jitsi's fork of the Prosody `mod_limits` pattern, installed through a global filter hook at load and removed at unload (jitsi-meet:resources/prosody-plugins/mod_rate_limit.lua:88, 243-249). It skips s2s sessions in both directions because `mod_s2s_whitelist` already restricts those peers to trusted hosts (199-208). The client IP comes from `util.lib.lua` `get_ip`, which honors the proxy header path (17). The MUC-layer join limiter in the mod_muc_rate_limit record works per room; this module works per connection and per IP.

## Behavior notes

1. Defaults: `rate_limit_login_rate` 3 logins/s per IP, `rate_limit_ip_rate` 2000 B/s for sessions from over-limit IPs, `rate_limit_session_rate` 1000 B/s for stanza violators, `rate_limit_timeout` 60 s, whitelist CIDRs `127.0.0.1` and `::1`, cache size 10000, `rate_limit_presence_rate` 4/s, `rate_limit_iq_rate` 15/s, `rate_limit_message_rate` 3/s, `rate_limit_max_violations` 10 (jitsi-meet:resources/prosody-plugins/mod_rate_limit.lua:22-46). All reload live on `config-reloaded` (251).
2. Two caches of `cache_size` entries hold per-IP login throttles and the limited-IP timestamp set (61-65). Whitelist matching parses each entry as CIDR (67-76); whole hosts can opt out (78-80).
3. Sessions with base type `s2sin` or `s2sout` skip all limiting. The comment records why: the whitelist already gates s2s, and a burst from a trusted node must not throttle (199-208).
4. Each new session gets a login poll against the per-IP throttle; a failure marks the IP limited with a timestamp (184-197, 83-86).
5. Each non-s2s session also gets three per-session stanza throttles (presence, iq, message) and a `stanzas/in` filter (218-224).
6. A stanza-rate violation on an already-throttled session increments the violation count; at 10 violations the session closes with condition `policy-violation` and text "Rate limit exceeded" (166-175).
7. A first violation throttles the session's read rate to `session_rate`. `throttle_session` prefers `conn:setlimit` (connection-level read limiting) with a timer that lifts it after the timeout; the fallback installs a `bytes/in` filter with a 2-second window that pauses the socket and schedules a 1-second-resolution resume of the outstanding bytes (89-118, 121-158).
8. A session from an already-limited IP starts throttled at `ip_rate`. If the IP was limited less than 5 seconds ago the module refreshes the timestamp, extending the window; after the full timeout the limit clears (226-240).
9. The `limited-ips` gauge publishes the limited-IP count on every stats update (253-257).

## Rust design

Port as a connection admission and read-throttle layer in the `xmpp` crate (R-xs-024, R-xs-001). Types: `RateLimitConfig` with the twelve defaults of fact 1 and live reload; `IpLimitTable { login: LruCache<IpAddr, TokenBucket>, limited: LruCache<IpAddr, Instant> }` bounded at cache_size; `SessionThrottle { presence, iq, message: TokenBucket, violations: u8, read_limit: Option<ReadLimit> }` on the connection state. The s2s skip becomes a `SessionKind::S2S` check on the connection.

The `setlimit` and pause/resume mechanics of fact 7 map to tokio: a read budget checked before each read, with the read task parked on a timer when the budget is empty (docs/09-rustdesk-transport-lessons.md#3.2 bounded queue and timed resume pattern). The close of fact 6 maps to the stream error `policy-violation`. Port the gauge of fact 9 with the same name.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Per-session token buckets as plain structs owned by the connection task, refilled lazily by elapsed time instead of timers | One time read and a few integer ops per stanza; no lock, no timer wakeup while idle | low | Checklist (docs/10-performance-playbook.md#5) items 1 and 3: this module sits on every inbound stanza (fact 5), so its cost multiplies by the docs/10 gate M5 stanza rate. Upstream already avoids timers on the happy path; the port must not add one |

## Tests and fixtures

No upstream spec exists for this module (unverified; none found under jitsi-meet/tests/prosody), so `tests_to_port` stays empty. Fixtures under `xmpp/rate-limit/`: a join burst over `login_rate` from one IP that throttles a new session, a presence burst that triggers `session_rate`, ten violations closing the stream with `policy-violation`, a whitelisted IP bypass, and the s2s skip.

## Open questions

1. Whether WebSocket and BOSH transports honor `conn:pause` semantics the way the filter assumes (fact 7), since BOSH has no persistent socket to pause. Resolve from the Prosody net code when the transport port lands. blocked: conn:pause semantics on BOSH/WebSocket — cite Prosody's net code at the transport port
2. Whether production deployments raise the defaults of fact 1. Resolve from docker-jitsi-meet config templates. resolved: production templates configure rate limits (docker-jitsi-meet prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua:345-371 RATE_LIMIT_* env); defaults are raised per deployment
