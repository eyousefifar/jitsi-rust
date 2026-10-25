---
id: jitsi-meet:resources/prosody-plugins/mod_turncredentials_http.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_turncredentials_http.lua
lang: lua
loc: 39
kind: source
subsystem: xmpp.prosody
priority: 1
target: xmpp
status: done
decision: port
risk: low
requirements: [R-xs-005]
touchpoints: ["XEP-0215 external services"]
rust_crates: [tokio, serde_json, axum]
perf_items: 0
tests_to_port: ["tests/prosody/mod_turncredentials_http_spec.js"]
fixtures_needed: ["xep-0215/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
---
## Purpose

Internal HTTP endpoint that dumps the configured XEP-0215 external services (TURN/STUN credentials) as one JSON document. It serves trusted backend services only; the file header forbids public exposure and there is no authentication (jitsi-meet:resources/prosody-plugins/mod_turncredentials_http.lua:1-9).

## In the system

It depends on Prosody's `external_services` module and calls its `get_services()` accessor (mod_turncredentials_http.lua:12-13). The client-facing path for the same data is XEP-0215 credentials IQ served to sessions (R-xs-005); this endpoint is the service-to-service variant. `async_handler_wrapper` from `util.lib.lua` keeps the HTTP connection open while the handler runs (util.lib.lua:186-225).

## Behavior notes

1. Route `GET turn-credentials` on the default path `/`, wrapped in `async_handler_wrapper` (mod_turncredentials_http.lua:31-39).
2. The response body is `cjson.safe.encode(get_services())` with content type `application/json`; the module adds no filtering, no per-caller scoping, and no credential minting (mod_turncredentials_http.lua:21-29).
3. There is no Authorization check of any kind; access control is expected from network placement (mod_turncredentials_http.lua:1-7).

## Rust design

Port as one `axum` (or hyper) route on the `xmpp` crate's internal admin listener: `GET /turn-credentials` serializes the same `ExternalService` list the XEP-0215 handler serves (R-xs-005). The Rust port should share one `ServiceStore` between the XEP-0215 IQ path and this route so both surfaces stay identical. Keep the endpoint unauthenticated but bind it to the internal listener only, matching the deployment contract of the header comment.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): internal backend polls, not client traffic; one JSON encode of a small config list per call.

## Tests and fixtures

Port `tests/prosody/mod_turncredentials_http_spec.js` (jitsi-meet:tests/prosody/mod_turncredentials_http_spec.js). Fixtures under `xep-0215/`: one captured JSON response body so the Rust serializer produces the same field set (`type`, `host`, `port`, `transport`, `username`, `password`, `expires`, `restricted`).

## Open questions

1. The exact JSON field names `get_services()` emits for each service come from Prosody's `mod_external_services`, not this file. Confirm the field set against the upstream Prosody source or a captured response before porting. Unverified. resolved: the field set comes from Prosody's mod_external_services.lua (turn/turns with behave-turn-rest credentials, :19-45, clone verified) — cite it for the JSON shape
