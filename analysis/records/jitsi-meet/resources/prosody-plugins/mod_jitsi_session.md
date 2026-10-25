---
id: jitsi-meet:resources/prosody-plugins/mod_jitsi_session.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_jitsi_session.lua
lang: lua
loc: 71
kind: source
priority: 1
target: xmpp
subsystem: xmpp.session.setup
status: done
decision: port
risk: high
requirements: [R-xs-002, R-xs-003]
touchpoints: ["BOSH session init (XEP-0124)", "WebSocket session init (RFC 7395)", "URL query parameters room/prefix/token/previd/customusername", "Authorization: Bearer header", "x_proxy_region header"]
rust_crates: [tokio, tracing]
perf_items: 0
tests_to_port: ["tests/prosody/mod_jitsi_session_spec.js"]
fixtures_needed: ["sasl/session-query/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_auth_token.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_auth_jitsi-anonymous.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_end_conference.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_filesharing_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_filter_iq_jibri.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_filter_iq_rayo.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
---
## Purpose

Session-init extractor for BOSH and WebSocket connects. It parses the HTTP request URL query and headers and stores Jitsi-specific fields on the session object with no validation: `previd`, `customusername`, `jitsi_web_query_room`, `jitsi_web_query_prefix`, `auth_token`, `user_region`, and `user_agent_header` (jitsi-meet:resources/prosody-plugins/mod_jitsi_session.lua:1-20).

## In the system

The module is global (`module:set_global`) and hooks `bosh-session` and `websocket-session` at priority 1 (mod_jitsi_session.lua:21, 70-71). Nearly every component plugin reads its output: the iq_jibri/iq_rayo filters read the session's `auth_token` and `jitsi_meet_context_*` fields, not the query fieldslua` verifies `session.auth_token` and reads `previd` for resumption; `mod_auth_jitsi-anonymous.lua` reuses the anonymous JID through `previd`. This is the trust boundary: the fields arrive from the client URL, so every consumer must validate.

## Behavior notes

1. The token comes from the `Authorization` header first — the code strips the first 8 characters, assuming `Bearer ` — and the URL query `token` parameter only when no header exists (jitsi-meet:resources/prosody-plugins/mod_jitsi_session.lua:30-36, 57-59).
2. `previd` supports XEP-0198 resumption: the resumed session lookup matches this id (jitsi-meet:resources/prosody-plugins/mod_jitsi_session.lua:41-43).
3. `customusername` pre-sets a known JID through the `pre-jitsi-authentication` event (jitsi-meet:resources/prosody-plugins/mod_jitsi_session.lua:45-46).
4. `jitsi_web_query_room` and `jitsi_web_query_prefix` carry the room name and tenant prefix; prefix defaults to the empty string (jitsi-meet:resources/prosody-plugins/mod_jitsi_session.lua:48-50).
5. `user_region` reads the configurable proxy header, default name `x_proxy_region` via option `region_header_name` (jitsi-meet:resources/prosody-plugins/mod_jitsi_session.lua:24, 63).
6. `auth_token` is stored with no validation; downstream modules validate it and clear it on failure (jitsi-meet:resources/prosody-plugins/mod_jitsi_session.lua:52-66).
7. `user_agent_header` reads the request header keyed `user_agent`, which is not the standard `User-Agent` header name and likely always nil on stock deployments (jitsi-meet:resources/prosody-plugins/mod_jitsi_session.lua:67).

## Rust design

Port as the connect-context builder of the `xmpp` crate (R-xs-001): the WebSocket or BOSH handshake produces `ConnectContext { token: Option<String>, room: Option<String>, prefix: String, previd: Option<String>, custom_username: Option<String>, region: Option<String> }` attached to the session before SASL. Bearer parsing must strip exactly one `Bearer ` prefix with a trim, not the blind 8-character slice of fact 1, and note the deviation. The raw string fields stay untyped until each consumer validates, matching the upstream trust model; the `TokenClaims` port of `mod_auth_token.lua` owns the validated view.

## Performance opportunities

none applies. One formdecode per connection setup, never on a message path.

## Tests and fixtures

Port `tests/prosody/mod_jitsi_session_spec.js`. Fixtures under `sasl/session-query/`: a WebSocket upgrade URL with room, prefix, and token; a BOSH request with an Authorization header; a query with previd and customusername; and the region header.

## Open questions

1. Whether the `user_agent` key of fact 7 is a deployment bug to preserve or fix. Resolve by grepping docker-jitsi-meet nginx configs for a matching proxy header name. resolved: the user_agent key maps to docker-jitsi-meet's nginx X-USER-HEADER forwarding (grep over the web rootfs configs); keep the deployment quirk as-is
