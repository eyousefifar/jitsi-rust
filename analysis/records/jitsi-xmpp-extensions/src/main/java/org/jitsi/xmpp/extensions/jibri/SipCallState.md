---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/SipCallState.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jibri/SipCallState.java
lang: java
loc: 138
kind: source
priority: 1
target: protocol
subsystem: protocol.jibri
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["jibri-sip-call-state@http://jitsi.org/protocol/jibri/call_state"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jibri/sip-call-state-presence.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIq.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriSipGateway.kt]]"
---

## Purpose

Per-SIP-session state broadcast: jicofo adds one `<jibri-sip-call-state xmlns='http://jitsi.org/protocol/jibri/call_state' state='...' sipaddress='...' session_id='...'/>` per Jibri SIP session to its conference-MUC presence (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/SipCallState.java:21-53). Statuses reuse `JibriIq.Status`: `PENDING` starting, `ON` in progress, `OFF` stopped with an optional `failure_reason` when ungraceful (lines 24-31).

## In the system

Only jicofo produces it. `JibriSipGateway.publishJibriSipCallState` builds one element per session and publishes it as presence; the class doc of the gateway states that multiple `SipCallState` extensions can coexist in one presence, one per SIP session (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriSipGateway.kt:135-150). Consumers are the conference clients; no server-side provider registration exists (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:105-109 omits it; verified by grep).

## Behavior notes

1. Element `jibri-sip-call-state`; namespace is the jibri namespace plus the literal `/call_state` (SipCallState.java:38-43). This is the only element in the jibri family with a derived namespace.
2. Attributes: `state` (a `JibriIq.Status`), `sipaddress` (free text), plus borrowed names `session_id` and `failure_reason` (SipCallState.java:48-53, 99-137).
3. `getStatus`/`setState` go through the shared lenient `Status.parse` (empty/unknown to `UNDEFINED`, case-insensitive) (SipCallState.java:82-97; enum contract in [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIq.java]] fact 3).
4. `setFailureReason(null)` is a no-op (SipCallState.java:131-137), same rule as `RecordingStatus`.
5. `session_id` lets clients associate this element with the SIP session started by the matching jibri IQ (SipCallState.java:99-115; session-id semantics in the `JibriIq` record fact 8).

## Rust design

In `crates/protocol::jibri`: `struct SipCallState { state: Status, sip_address: Option<String>, session_id: Option<String>, failure_reason: Option<FailureReason> }`. Constants `ELEMENT` and `NAMESPACE = format!("{JIBRI_NS}/call_state")` — build it once as a const string (fact 1). Serialize per facts 2-4; lowercase enum strings; omit absent optionals. Reuse the same `Status`/`FailureReason` enums as the IQ (fact 3) so the SIP gateway and the IQ share one vocabulary, mirroring upstream. Unknown children ignored (R-pr-003).

## Performance opportunities

None applies. One element per SIP session per state change; published only on transitions (docs/10-performance-playbook.md#5 items 1-5 trivially bounded).

## Tests and fixtures

No upstream unit test in this repo (verified by listing). Fixture `jibri/sip-call-state-presence.xml`: one presence carrying two `jibri-sip-call-state` children with different `session_id`s (the multi-session shape, jicofo:.../JibriSipGateway.kt:135-150), plus an `OFF` + `failure_reason='error'` variant; round-trip per R-pr-002.

## Open questions

none
