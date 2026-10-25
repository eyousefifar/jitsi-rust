---
id: jibri:src/main/kotlin/org/jitsi/jibri/webhooks/v1/WebhookClient.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/webhooks/v1/WebhookClient.kt
lang: kt
loc: 141
kind: source
priority: 1
target: recorder
subsystem: recorder.webhooks
status: done
decision: port
risk: medium
requirements: []
touchpoints: []
rust_crates: [tokio, reqwest, serde, tracing]
perf_items: 1
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/webhooks/v1/WebhookClientTest.kt"]
fixtures_needed: ["webhooks/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/webhooks/v1/Events.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/TaskPools.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/Main.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/JibriStatusManager.kt]]"
---
## Purpose

`WebhookClient` POSTs jibri events to a set of subscriber base URLs: overall status to `<base>/v1/status` and session status to `<base>/v1/session/status` (jibri:src/main/kotlin/org/jitsi/jibri/webhooks/v1/WebhookClient.kt:48-50, 90-128). This is jibri's autoscaler integration.

## In the system

`Main` constructs it with the configured jibri id, adds subscribers from `jibri.webhook.subscribers`, registers it as a `JibriStatusManager` handler, and refreshes status every minute (Main.kt:75-92). `HttpApi` calls `updateSessionStatus` from its per-session status handler for `Running`/`Finished`/`Error` (HttpApi.kt:154-202). Payloads are defined in [jibri:src/main/kotlin/org/jitsi/jibri/webhooks/v1/Events.kt].

## Behavior notes

1. The Ktor client uses the Apache5 engine with the default SSL context (WebhookClient.kt:53-57) and is configured with `expectSuccess = false`, Jackson content negotiation, a 2 second request timeout, and optional bearer auth (WebhookClient.kt:67-80).
2. Auth: `jibri.jwt-info` is optional config (WebhookClient.kt:61-64); when present, a `RefreshingJwt` delegate supplies the bearer token (WebhookClient.kt:65). `org.jitsi.jwt` is the jitsi-jwt library, not in `reference/`; its refresh mechanics are unverified.
3. Subscribers live in a `CopyOnWriteArraySet` of base URLs, with plain add/remove (WebhookClient.kt:60, 82-88).
4. `updateStatus` is `runBlocking`: it launches one coroutine per subscriber on the ioPool dispatcher, POSTs `JibriEvent.HealthEvent` to `<base>/v1/status`, and logs non-200 responses (WebhookClient.kt:90-108). `updateSessionStatus` mirrors it for `SessionEvent` to `<base>/v1/session/status` (WebhookClient.kt:110-128).
5. `runBlocking` waits for all child coroutines, so each update blocks its caller until every subscriber's POST settles; subscribers run in parallel, worst case about 2 s (WebhookClient.kt:90-108). Callers run it inside the synchronous status publish (`StatusPublisher` handlers, StatusPublisher.kt:49-55, wired at Main.kt:80-82), so webhook latency stalls status transitions; the one-minute refresh parks the single recurring-pool thread the same way (Main.kt:87-92).
6. Only `HttpRequestTimeoutException` is caught and logged; a non-200 response is logged, but any other failure (connection refused, TLS) propagates out of the coroutine through `runBlocking` into the status-publishing thread (WebhookClient.kt:100-105, 123-125; no retry logic exists in the file).
7. `postJson` sets `ContentType.Application.Json` (WebhookClient.kt:135-141).
8. The upstream test swaps `TaskPools.ioPool` for an in-place executor and uses Ktor's `MockEngine`, covering the POST path, the `jibriId` field, and tolerance of a 400 response (WebhookClientTest.kt:76-125).

## Rust design

`struct WebhookClient { jibri_id: String, subscribers: RwLock<HashSet<String>>, http: reqwest::Client }` built with rustls, a 2 s total timeout per request (fact 1), and an optional bearer token refreshed on a timer (fact 2; resolve the refresh source before enabling — open question 1). `update_status`/`update_session_status` become async fns: snapshot the subscriber set, `JoinSet::spawn` one POST per subscriber, log non-200 and per-task errors, and never propagate (fixes fact 6 without changing any observable contract: delivery is best-effort, nothing consumes the exception). Serialization per the Events record. Keep the two URL paths and JSON bodies byte-identical.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Fire-and-forget fan-out: do not block status transitions on subscriber POSTs (drop fact 5's `runBlocking`) | Status changes stop stalling up to ~2 s on dead subscribers | low | Checklist item 3: blocking waits move off the calling path; delivery has no consumer of its return value (fact 6) |

## Tests and fixtures

Port `WebhookClientTest.kt` against a local mock server (wiremock): URL paths `/v1/status` and `/v1/session/status`, POST method, JSON body containing `jibriId`, 200 and 400 tolerated, timeout tolerated (WebhookClientTest.kt:76-128). Requires the `webhooks/` golden payloads from the Events record. `risk: medium` plus the autoscaler-facing contract justifies both.

## Open questions

1. `RefreshingJwt` (fact 2): which grant and refresh interval the upstream library uses. Resolve by locating jitsi-jwt sources; until then the Rust client sends no auth when `jwt-info` is absent, matching the configured default. blocked: locating jitsi-jwt sources; until then the rust client sends no auth when `jwt-info` is absent, matching the configured default — not answerable statically in this pass
2. Whether any deployment sets `jibri.webhook.subscribers` together with JWT; a docker-jitsi-meet template grep would confirm. blocked: needs live capture or deployment survey — not statically answerable

## 