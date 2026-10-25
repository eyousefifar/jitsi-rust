---
id: jibri:src/main/kotlin/org/jitsi/jibri/webhooks/v1/Events.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/webhooks/v1/Events.kt
lang: kt
loc: 29
kind: source
priority: 1
target: recorder
subsystem: recorder.webhooks
status: done
decision: port
risk: high
requirements: []
touchpoints: []
rust_crates: [serde]
perf_items: 0
tests_to_port: []
fixtures_needed: ["webhooks/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/webhooks/v1/WebhookClient.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/JibriStatusManager.kt]]"
---
## Purpose

`JibriEvent` is the webhook payload model jibri pushes to autoscaler-style subscribers: a `HealthEvent` carrying overall status and a `SessionEvent` carrying one session's status (jibri:src/main/kotlin/org/jitsi/jibri/webhooks/v1/Events.kt:26-29). The JSON shapes below are the wire parity surface.

## In the system

`WebhookClient` is the only producer: it serializes `HealthEvent` in `updateStatus` (WebhookClient.kt:96-98) and `SessionEvent` in `updateSessionStatus` (WebhookClient.kt:116-118), using Ktor's Jackson content negotiation (WebhookClient.kt:69-71). The payloads come from `JibriStatusManager` ([jibri:src/main/kotlin/org/jitsi/jibri/status/JibriStatusManager.kt]) and from `HttpApi`'s per-session status handler (HttpApi.kt:154-202).

## Behavior notes

1. Wire shape, health event: `{"jibriId": <str>, "status": {"busyStatus": <enum>, "health": {"healthStatus": <enum>, "details": {<component>: {"healthStatus": <enum>, "detail": <str>}}}}}`. Fields come from `JibriEvent.jibriId` + `JibriStatus` (Events.kt:27; JibriStatusManager.kt:46-50); the `jibriId` field name is verified in WebhookClientTest.kt:119.
2. Wire shape, session event: `{"jibriId": <str>, "session": {"sessionId": <str>, "status": <enum>, "sipAddress": <str|null>, "failure": {"reason": <str|null>, "error": <str|null>|obj, "shouldRetry"...}, "shouldRetry": <bool|null>}}` (Events.kt:28; JibriStatusManager.kt:56-62).
3. Serialization is Jackson with no custom config (WebhookClient.kt:69-71), so: property names stay camelCase; enums serialize by name — `BUSY`/`IDLE`/`EXPIRED` (ComponentBusyStatus.kt:17-27), `HEALTHY`/`UNHEALTHY` (ComponentHealthStatus.kt:21-24), and JibriIq status names `ON`/`OFF`/`PENDING`/`UNDEFINED` (jitsi-xmpp-extensions:.../jibri/JibriIq.java:712-745); nulls serialize as `null` (no `NON_NULL` setting present in the file).
4. The sealed class adds no discriminator: Jackson writes only the concrete fields, so both event kinds share a flat object with `jibriId` plus one payload key (Events.kt:26-29).
5. Delivery is fire-and-forget HTTP POST with a 2 s timeout; failures are logged, never queued or retried (WebhookClient.kt:100-105, 123-125).

## Rust design

`decision: port` as serde types in `crates/recorder::webhooks`. Two structs mirroring the bodies exactly: `HealthEventBody { jibri_id: String, status: JibriStatus }` and `SessionEventBody { jibri_id: String, session: JibriSessionStatus }`, `#[serde(rename_all = "camelCase")]`, with `Option` fields serializing as `null` (serde default) to match fact 3. Enum variants keep the upstream names verbatim. Do not use a tagged Rust enum, which would add a discriminator fact 4 forbids. Payload structs (`JibriStatus`, `OverallHealth`, `ComponentHealthDetails`, `JibriSessionStatus`) get serde derives in the status record and are reused here.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Two small objects per webhook, once per status change or session event. Checklist item 5: message rate is per status change, not per packet |

## Tests and fixtures

`risk: high` because these JSON bodies are the autoscaler contract. No upstream unit test serializes the full payload (WebhookClientTest checks only the URL and `jibriId` at WebhookClientTest.kt:105-125), so fixtures carry the parity gate: `fixtures_needed: ["webhooks/"]` must contain one golden health-event body and one golden session-event body (with null `sipAddress` and a populated `failure`) byte-compared against the Rust serialization. Capture the goldens from a live jibri or hand-build them from facts 1-3 and review.

## Open questions

1. The exact consumer (the docker-jitsi-meet autoscaler sidecar) is not in `reference/`; its tolerances (unknown fields, enum additions) are unverified. Resolve by finding the sidecar repo or a deployment capture. blocked: finding the sidecar repo or a deployment capture — not answerable statically in this pass
2. Whether `error` in `JibriFailure` serializes as a string or an object depends on `JibriError.toString`/Jackson treatment; pin it when the `error/JibriError.md` payload is fixture-captured. blocked: needs live capture or deployment survey — not statically answerable

## 