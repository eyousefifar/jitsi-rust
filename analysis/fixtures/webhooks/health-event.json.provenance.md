Source: reference/jibri/src/main/kotlin/org/jitsi/jibri/webhooks/v1/Events.kt + reference/jibri/src/main/kotlin/org/jitsi/jibri/status/JibriStatusManager.kt + WebhookClientTest.kt
Record: analysis/records/jibri/src/test/kotlin/org/jitsi/jibri/webhooks/v1/WebhookClientTest.md

Jackson serialization of JibriEvent.HealthEvent("test", JibriStatus(ComponentBusyStatus.IDLE,
OverallHealth(ComponentHealthStatus.HEALTHY, mapOf()))) - the exact values the test builds.
Field names are the Kotlin properties: jibriId (from JibriEvent), status, busyStatus,
health, healthStatus, details. The test pins body equality against
jacksonObjectMapper().writeValueAsString(...) and the literal contains-check "jibriId":"test".
Envelopes: POST <subscriber>/v1/status, content type application/json, one request per
status update per subscriber, no dedup/backoff, 2 s request timeout, optional bearer JWT.
