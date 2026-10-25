---
id: jitsi-meet:resources/prosody-plugins/mod_muc_resource_validate.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_muc_resource_validate.lua
lang: lua
loc: 127
kind: source
priority: 1
target: xmpp
subsystem: xmpp.muc.resource-validate
status: done
decision: port
risk: low
requirements: [R-xs-010, R-xs-002]
touchpoints: ["MUC occupant nickname (resourcepart)", "XMPP error cancel/not-allowed"]
rust_crates: [regex, tokio]
perf_items: 0
tests_to_port: ["tests/prosody/mod_muc_resource_validate_spec.js"]
fixtures_needed: ["muc/resource-validate/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_rate_limit.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
---
## Purpose

Validates the resourcepart of the MUC JID (the occupant nickname) at join time and rejects MUC nick changes. A valid nickname matches `^[a-zA-Z0-9][a-zA-Z0-9_]*$`; an optional strict mode pins anonymous-domain users to a nickname derived from their server-assigned username (jitsi-meet:resources/prosody-plugins/mod_muc_resource_validate.lua:1-19).

## In the system

Both hooks run at priority 11 on `muc-occupant-pre-join` and `muc-occupant-pre-change`, ahead of `mod_muc_max_occupants` (10) and the rate limiter (9) in the join gate chain (jitsi-meet:resources/prosody-plugins/mod_muc_resource_validate.lua:124-125; mod_muc_max_occupants.lua:71; mod_muc_rate_limit.lua:191). `is_healthcheck_room` comes from `util.lib.lua`. The 8-character prefix rule matches the client-generated join nickname convention (unverified which client code path produces it; see open questions).

## Behavior notes

1. Health-check rooms skip all checks (jitsi-meet:resources/prosody-plugins/mod_muc_resource_validate.lua:63-65, 100-102). Senders with no user part (component JIDs) skip the join check (70-72).
2. A join with a missing or pattern-invalid MUC resource is rejected with `cancel/not-allowed` and text "Invalid resource" (74-80).
3. `anonymous_strict` (option, default false) rejects an anonymous-domain user whose MUC resource differs from the first 8 characters of the real JID username; error text "Invalid anonymous user ID" (38-46, 82-91).
4. The anonymous-domain decision reads `prosody.hosts[domain].users.name` at join time and tests membership in the `anonymous_auth_methods` set, which defaults to `{anonymous, jitsi-anonymous, token}`. No static domain list exists (13-14, 48-57).
5. `muc-occupant-pre-change` rejects any new resource different from the current occupant nick with `cancel/not-allowed` and text "Nick changes are not allowed"; a missing `orig_occupant` passes (97-119). Display-name changes ride the presence `<nick/>` child and stay unaffected (16-19).
6. Both options reload live on the global `config-reloaded` event (41-46, 127).

## Rust design

Port as the first gate of the `xmpp` crate MUC join and nick-change pipeline (R-xs-010). Types: `ResourcePolicy { pattern: Regex, anonymous_strict: bool, anonymous_auth_methods: HashSet<String> }` with live reload through the config channel. The anonymous check needs the auth-provider name per host in the connection context (`auth_method: String` on the session), replacing the `prosody.hosts` peek. Rejections map to XMPP `cancel/not-allowed` with the two exact texts of facts 2 and 5.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): one regex match and one or two string comparisons per join, and one nick comparison per pre-change; joins are the rare path next to the message stream, and the docs/10 gate M5 join storm still leaves this microseconds. The Rust port can precompile the pattern once, which upstream also does at load time (line 36).

## Tests and fixtures

Port `tests/prosody/mod_muc_resource_validate_spec.js` (jitsi-meet:tests/prosody/mod_muc_resource_validate_spec.js). Fixtures under `muc/resource-validate/`: joins with a leading-underscore resource, a non-alphanumeric resource, a valid resource, an anonymous-strict mismatch and match, and a nick-change rejection.

## Open questions

1. Which client code produces the 8-character UUID-prefix nickname that `anonymous_strict` expects. Resolve by grepping lib-jitsi-meet for the nickname derivation at join time. blocked: 8-char UUID-prefix nickname producer — grep lib-jitsi-meet join-time derivation at the client workstream
2. Whether `anonymous_auth_methods` needs a per-deployment override in our deployment config beyond the default three. Resolve during configuration porting. blocked: anonymous_auth_methods per-deployment override — configuration-port decision
