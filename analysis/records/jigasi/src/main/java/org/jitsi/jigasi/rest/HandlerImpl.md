---
id: jigasi:src/main/java/org/jitsi/jigasi/rest/HandlerImpl.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/rest/HandlerImpl.java
lang: java
loc: 474
kind: source
priority: 1
target: sip
subsystem: sip.rest
status: done
decision: port
risk: medium
requirements: [R-fc-010, R-fc-006]
touchpoints: []
rust_crates: [axum, serde_json, tokio]
perf_items: 2
tests_to_port: []
fixtures_needed: ["sip/rest-json/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/rest/RESTUtil.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/rest/AbstractJSONHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/rest/RESTBundleActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JigasiBundleActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AbstractGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/stats/Statistics.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/health/Health.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControlMucActivator.java]]"
---
## Purpose

`HandlerImpl` is jigasi's public JSON API, mounted at `/*` on the REST Jetty: `GET /about/health`, `GET /about/stats`, `POST /about/shutdown`, `GET /debug`, and the live call-control MUC configuration endpoints under `/configure/call-control-muc/` (jigasi:src/main/java/org/jitsi/jigasi/rest/HandlerImpl.java:44-115, 215-286). The class doc table is the API contract.

## In the system

`RESTBundleActivator` constructs it with the shutdown flag and mounts it at `/*` (jigasi:src/main/java/org/jitsi/jigasi/rest/RESTBundleActivator.java:76-78). The constructor registers itself as a `GatewayListener` on every gateway for cumulative stats (HandlerImpl.java:175-186). It reads gateway state from `JigasiBundleActivator.getAvailableGateways()`, health from `Health`, stats from `Statistics`, and MUC accounts from `CallControlMucActivator`. The JSON wire shapes here pair with the `Statistics` and `AbstractGateway.getDebugState` records; the `/configure` account-property map is a config shape, distinct from the SIP INFO JSON protocol covered by the upcoming `sip/SipInfoJsonProtocol` record.

## Behavior notes

1. `GET /about/health`: 503 when any gateway reports `isReady() == false` (HandlerImpl.java:199-204); otherwise `sendJSON` runs `Health.check()` — 200 `{}` when healthy, 500 `{reason: message}` when not (HandlerImpl.java:355-381). `Health.check` semantics: `CallManager.isHealthy()` false, SIP checker failure, "GW not ready.", or "No gateways configured." all throw (jigasi:src/main/java/org/jitsi/jigasi/health/Health.java:110-137).
2. `sendJSON` is `static synchronized`, serializing all health responses process-wide (HandlerImpl.java:355-358). The comment says health is cached; the actual check only reads cached checker results (Health.java:102-107).
3. `GET /about/stats`: 503 when there are no gateways (HandlerImpl.java:319-322); otherwise `Statistics.sendJSON` returns one flat JSON object of counters, gauges, thread count, timestamp, and shutdown flag (jigasi:src/main/java/org/jitsi/jigasi/stats/Statistics.java:434-483).
4. `POST /about/shutdown`: 503 unless `org.jitsi.jigasi.ENABLE_REST_SHUTDOWN` is true (HandlerImpl.java:228-235); on POST it returns 200 first and enables graceful shutdown mode on a raw new thread (HandlerImpl.java:236-243). Non-POST gets 405.
5. `GET /debug`: `{gateways: {"<hashCode>": <gateway debugState>}}`, each gateway object `{sessions: {"<displayName>": <session debugState>}}` (HandlerImpl.java:292-308; jigasi:src/main/java/org/jitsi/jigasi/AbstractGateway.java:125-141).
6. `/configure/call-control-muc/list`, GET only: 200 with a JSON array of configured MUC account ids (HandlerImpl.java:393-401; CallControlMucActivator.java:526-541).
7. `/configure/call-control-muc/add|remove`, POST + JSON only: non-JSON content type gets 415 via `RESTUtil.isJSONContentType` (HandlerImpl.java:403-413; jigasi:src/main/java/org/jitsi/jigasi/rest/RESTUtil.java:41-59); unparseable body or a missing/non-string `id` gets 400 (HandlerImpl.java:415-439).
8. `add` delegates to `CallControlMucActivator.addCallControlMucAccount(id, body)`: same id with same `ACCOUNT_UID` is a warn-and-return no-op, same id with different UID removes first, a reconnect-persistence flag is set, and account load failure throws -> 500 (HandlerImpl.java:441-457; jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControlMucActivator.java:428-483).
9. `remove` maps the boolean result to 200/400; unknown sub-targets get 404 (HandlerImpl.java:459-472).
10. `onSessionRemoved` accumulates the lifetime stats: +1 conference, participants minus 1 (focus not counted), plus session duration in seconds (HandlerImpl.java:334-344).

## Rust design

An `axum` router in `sip::rest::api` mounted by the server from [jigasi:src/main/java/org/jitsi/jigasi/rest/AbstractJettyBundleActivator.java]. Handlers hold an `Arc<AppState>` with the gateway registry handle, the shutdown flag, and a stats accumulator. Facts map directly: health is an async handler returning `StatusCode` plus `Json<Option<Reason>>`; graceful shutdown (fact 4) sets a `watch::Sender<bool>` that the session-drain task consumes, so no raw thread; stats accumulation (fact 10) moves into the gateway events channel so the listener-registration pattern (fact: constructor) disappears. The MUC add/remove endpoints call into the `sip` crate's XMPP account manager; the exact JSON body contract is `{id: string, ...account properties}` (fact 8). Keep every status code and the `{reason}` body shape exactly; automation polls these endpoints. Fact 2's class-level lock must NOT be ported — serialize on the state's own granularity instead; `Health.check` reading cached results makes the lock semantically free but it is still a global bottleneck under scrape storms.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Drop the `static synchronized` health lock (fact 2) | No global serialization of health checks | low | Checklist item 3: one lock per request on a polled endpoint; k8s liveness plus prometheus blackbox probes can stack |
| Precompute the `/debug` payload per state change instead of per request | O(changed session) work instead of O(sessions) JSON build per scrape | medium | Checklist items 1 and 5: every `/debug` hit rebuilds the full tree of every session of every gateway (fact 5); at 100+ concurrent calls a monitor storm is possible |

Checklist (docs/10#5): 1. per-request allocations are the JSON trees themselves. 2. one parse (MUC body) — keep. 3. the `synchronized` lock (fact 2) is the only lock. 4. no syscalls beyond the socket. 5. at 10x (many scrapers plus many calls), `/debug` and the stats rebuild break first. 6. techniques: none from the packet-path tables apply.

## Tests and fixtures

No `HandlerImplTest` upstream (`src/test/java/org/jitsi/jigasi/rest/` holds only `RESTUtilTests.java`). `decision: port` therefore carries this written reason per docs/11 3.1 rule 2. Port-level tests to write: health 200/500/503 matrix (facts 1-2), stats 503-empty gateways (fact 3), shutdown flag off->503 on->200 (fact 4), MUC add/remove/list status matrix incl. 415/400/404 (facts 6-9). Fixture `sip/rest-json/`: one captured body per endpoint from a live jigasi (health, stats, debug, muc-list, muc-add body).

## Open questions

1. The prompt context mentions a `/dial` REST route in this file. The current source has no dial endpoint (grep over `reference/jigasi/src/main/java/org/jitsi/jigasi/rest/` finds none); SIP dial-out arrives via the XMPP call-control IQs instead. Confirm against an older jigasi tag if a `/dial` API parity item exists. blocked: not answerable from the corpus; needs port-time verification
2. `enableGracefulShutdownMode` runs on a detached thread (fact 4); whether it is idempotent under double-POST is decided in the `JigasiBundleActivator` record. Resolve there before porting the shutdown flag. blocked: port design decision (record the choice at implementation time)

## 