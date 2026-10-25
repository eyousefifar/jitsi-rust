---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/v2/conferences/Conferences.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/v2/conferences/Conferences.java
lang: java
loc: 184
kind: source
priority: 1
target: bridge
subsystem: control.rest
status: done
decision: port
risk: medium
requirements: [R-mx-010]
touchpoints: ["conference-modify@jitsi:colibri2", "conference-modified@jitsi:colibri2"]
rust_crates: [axum, serde_json]
perf_items: 0
tests_to_port: []
fixtures_needed: ["colibri2/rest-create-request.json", "colibri2/rest-create-response.json", "colibri2/rest-error.json"]
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONDeserializer.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializer.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/ConferenceSpeechActivity.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/rest/RestApis.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
---
## Purpose

The Colibri2 REST surface for conferences: `POST /colibri/v2/conferences` (create), `PATCH /{meetingId}` (modify), `GET /{meetingId}/dominant-speaker-identification` (debug). It maps JSON bodies to `ConferenceModifyIQ` and feeds the same handler as the XMPP path (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/v2/conferences/Conferences.java:87-163).

## In the system

Mounted under `@EnabledByConfig(RestApis.COLIBRI)` (Conferences.java:37-38). Construction flow: JAX-RS injects `Videobridge` (Conferences.java:43-44). The JSON layer is the `Colibri2JSONDeserializer`/`Colibri2JSONSerializer` pair from jitsi-xmpp-extensions (Conferences.java:112, 151, 180; their records exist). The resulting `ConferenceModifyIQ` goes to `videobridge.handleConferenceModifyIq(request)` (Conferences.java:167), which is the same entry the XMPP `Colibri2ConferenceHandler` reaches; that is why this file is thin. The wave-15 JSON deserializer/serializer records are the counterparts for the wire mapping.

## Behavior notes

1. `GET /colibri/v2/conferences` (list) is not implemented: it throws 501 with an upstream note asking for use cases (Conferences.java:46-52).
2. `GET /{meetingId}` resolves the conference by meeting id, 404 when absent, then also throws 501 (Conferences.java:54-68). Lookup key is meeting id, not the colibri conference id (Conferences.java:59).
3. `GET /{meetingId}/dominant-speaker-identification` 404s on unknown meeting id, else returns `conference.getSpeechActivity().getDebugState(DebugStateMode.FULL)` (Conferences.java:70-85). This is the only conference-scoped GET that works.
4. `POST` (create) parses the body as a JSON object (400 when the parse fails or the root is not an object) and deserializes it into a full `ConferenceModifyIQ` (Conferences.java:87-120). The meeting id comes from inside the JSON, not the URL.
5. `PATCH /{meetingId}` 404s on unknown id, parses the body, deserializes a partial `ConferenceModifyIQ`, then forces `setMeetingId(meetingId)` from the URL (Conferences.java:122-163).
6. Both POST and PATCH run `getVideobridgeIqResponseAsJson`: call `handleConferenceModifyIq`; an IQ error becomes HTTP 400 with the error's descriptive text; a non-error non-`ConferenceModifiedIQ` result becomes 500; success serializes to `conference-modified` JSON (Conferences.java:165-183). Status-code map: `colibri2` errors land as 400, internal shape mismatch lands as 500 (Conferences.java:169-178).
7. The handler is synchronous: the HTTP thread blocks in `handleConferenceModifyIq` (Conferences.java:167). Upstream runs endpoint creation on executor queues inside the bridge; the REST thread just waits (the queue depth is TaskPools' pool configuration, outside this file).

## Rust design

Three `axum` routes in the admin/colibri server, gated by the `colibri` flag. Request parsing reuses the protocol crate's colibri2 JSON model (the deserializer's Rust twin from crates/protocol, R-fc-005). The handler builds a `ConferenceModifyIq` and enqueues it on the same conference-control task queue the XMPP path uses, then awaits a `oneshot` reply instead of blocking a worker thread (fact 7). Errors map to typed HTTP responses: 400 with the colibri2 error text, 404 for unknown meeting id, 501 for the two unimplemented GETs (facts 1-3, 6). Keep the response JSON byte-shape equal to `Colibri2JSONSerializer` output; jicofo does not consume REST colibri2, but tools built on it do.

## Performance opportunities

None applies. Control-plane REST, per-request cost is JSON plus one conference operation (docs/10-performance-playbook.md#5 items 1-6: one parse + one serialize per request is the contract; no per-packet work; no locks of its own; at 10x scale the bridge's conference queue is the bottleneck, not this file).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

## Tests and fixtures

No upstream REST test for this file. Required fixtures: `colibri2/rest-create-request.json` (a real POST body), `colibri2/rest-create-response.json` (its 200 body from a stock bridge), `colibri2/rest-error.json` (a 400 body with a colibri2 error text). The Colibri2JSONDeserializer/Serializer records' fixtures cover the XML side; these three pin the REST status-code contract.

## Open questions

1. Whether any shipped tool creates conferences over REST colibri2 in practice (jicofo uses XMPP only, per Colibri2Session record); if none, this route is parity-only. resolved: none found — grep of reference/jicofo and reference/jitsi-meet for `colibri/v2` REST usage returns no hits (jicofo drives conferences over XMPP only), so the route is parity-only for external tooling; see analysis/records/jitsi-videobridge/jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/v2/conferences/Conferences.md fact 7 for the synchronous-handler consequence.
