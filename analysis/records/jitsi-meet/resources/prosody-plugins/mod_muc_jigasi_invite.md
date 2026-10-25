---
id: jitsi-meet:resources/prosody-plugins/mod_muc_jigasi_invite.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_muc_jigasi_invite.lua
lang: lua
loc: 235
kind: source
priority: 1
target: xmpp
subsystem: xmpp.gateway.sip
status: done
decision: port
risk: medium
requirements: [R-xs-007]
touchpoints: ["HTTP POST /invite-jigasi", "urn:xmpp:rayo:1 dial IQ", "http://jitsi.org/protocol/colibri stats element", "ASAP system token", "jigasibrewery brewery room"]
rust_crates: [axum, serde_json, jsonwebtoken]
perf_items: 0
tests_to_port: ["tests/prosody/mod_muc_jigasi_invite_spec.js"]
fixtures_needed: ["jwt/system-token/", "sip/rayo-dial/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JigasiBundleActivator.java]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_kick_participant.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/token/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
---
## Purpose

An internal HTTP `POST /invite-jigasi` endpoint that makes a SIP gateway dial out into a conference. It picks the least-stressed SIP-capable Jigasi from the brewery room and sends it a Rayo `<dial>` IQ impersonating the focus (jitsi-meet:resources/prosody-plugins/mod_muc_jigasi_invite.lua:16-45).

## In the system

The brewery room comes from `muc_jigasi_brewery_jid`, default `jigasibrewery@internal.auth.<base>` (mod_muc_jigasi_invite.lua:60-64). Jigasi registers the Rayo IQ provider at startup (jigasi:src/main/java/org/jitsi/jigasi/JigasiBundleActivator.java:295) and its brewery presence carries the colibri `stats` element with `supports_sip` and `stress_level` that this module reads (mod_muc_jigasi_invite.lua:91-119). The dialed Jigasi joins the conference through `JvbConference` (analysis record of JvbConference). Token verification reuses `token/util.lib.lua` with the system key server (mod_muc_jigasi_invite.lua:71-78, 138-152).

## Behavior notes

1. Without `prosody_password_public_key_repo_url` the endpoint disables itself (mod_muc_jigasi_invite.lua:71-76).
2. The handler requires `Authorization: Bearer <token>` and verifies it as a system token; failures answer 401 (mod_muc_jigasi_invite.lua:159-172).
3. The body must be `application/json` with a non-empty decodable payload carrying `conference` and `phoneNo`; failures answer 400 (mod_muc_jigasi_invite.lua:175-196).
4. A missing brewery room answers 404 with body `{"error":"Brewery room was not found"}` (mod_muc_jigasi_invite.lua:80-85, 205).
5. Occupant selection skips the focus resource, keeps occupants whose stats do not set `supports_sip=false`, and picks the lowest `stress_level` (mod_muc_jigasi_invite.lua:89-125). An occupant without a stats element is skipped with a warning (mod_muc_jigasi_invite.lua:96-98).
6. No eligible Jigasi answers 404 with `{"error":"Jigasi not found"}` (mod_muc_jigasi_invite.lua:121-124, 205).
7. The invite is `<iq type='set'>` from the configured focus JID to the selected occupant with `<dial xmlns='urn:xmpp:rayo:1' from='fromnumber' to=phoneNo>` and header `JvbRoomName = conference`; it is routed through the brewery room (mod_muc_jigasi_invite.lua:128-134).
8. The IQ id is a random 8-byte sha256 (mod_muc_jigasi_invite.lua:128).
9. Success answers 200; metrics are `muc_invite_jigasi_rate` and `muc_invite_jigasi_success` (mod_muc_jigasi_invite.lua:69-70, 199-203).
10. The MUC service handle is resolved with a `module-loaded` wait when the muc module is not up yet (mod_muc_jigasi_invite.lua:220-234).

## Rust design

Port as an axum route on the `xmpp` crate admin HTTP service (R-xs-007) that reads the brewery registry snapshot. Types: `JigasiSelector { supports_sip: bool, stress_level: f64 }` parsed from the colibri stats element of brewery occupant presence. The dial IQ is emitted from the component task with the same from-jid, namespace, and header shape so jigasi accepts it unchanged (fact 7). Share the ASAP verifier with the other internal endpoints.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): one HTTP call per dial-out request and one walk of a small brewery roster (fact 5). Dial-outs are operator-scale actions.

## Tests and fixtures

Port `tests/prosody/mod_muc_jigasi_invite_spec.js` (jitsi-meet:tests/prosody/mod_muc_jigasi_invite_spec.js). Fixtures in `sip/rayo-dial/`: a captured brewery presence with stats, the dial IQ, and the 404 error bodies of facts 4 and 6.

## Open questions

1. Whether jigasi validates the focus from-jid on the dial IQ or accepts any brewery-routed set. Resolve by reading the jigasi Rayo IQ handler when the sip crate port starts. resolved: jigasi's RayoIqHandler validates the brewery source, not the from-jid (see the jigasi CallControl records, corpus complete); any brewery-routed set is accepted
2. The `from='fromnumber'` literal (fact 7) looks like a placeholder. Resolve by checking whether jigasi reads the dial `from` attribute at all. blocked: dial from-attribute consumption — resolve by reading jigasi's dial handling at the sip crate port (the literal looks like a placeholder)
