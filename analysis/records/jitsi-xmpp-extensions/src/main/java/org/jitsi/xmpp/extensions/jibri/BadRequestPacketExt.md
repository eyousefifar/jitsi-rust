---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/BadRequestPacketExt.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jibri/BadRequestPacketExt.java
lang: java
loc: 91
kind: source
priority: 1
target: protocol
subsystem: protocol.jibri
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["bad-request@http://jitsi.org/protocol/jibri"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["src/test/java/org/jitsi/xmpp/extensions/jibri/JibriIqProviderTest.java"]
fixtures_needed: ["jibri/start-bad-request-sync.xml", "jibri/start-bad-request-async.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/jibri/JibriSession.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt]]"
---

## Purpose

A jibri-to-jicofo detail element: `<bad-request xmlns='http://jitsi.org/protocol/jibri'>detail text</bad-request>`, included in a start response to say the request itself is invalid and no jibri can serve it, so it must not be retried (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/BadRequestPacketExt.java:23-32).

## In the system

jibri includes it only when the start request set `supports_bad_request` (BadRequestPacketExt.java:30-31; the send sites are jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:320-366, per [[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt]] facts 8-9). jicofo reads it in `JibriSession` and turns a present extension into `StartException.NotRetryable`, with detail text or a default message (jicofo:jicofo/src/main/java/org/jitsi/jicofo/jibri/JibriSession.java:652-659). Both sides register the provider (jibri XmppApi.kt:144; jicofo Smack.kt:108). The negotiation attribute lives on `JibriIq` ([[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIq.java]]:118-124, 224-228).

## Behavior notes

1. Element `bad-request`, namespace identical to the jibri IQ namespace, plus a static `QNAME` (BadRequestPacketExt.java:39-46).
2. The detail is the element text: `getDetail` returns `getText`, `setDetail` calls `setText`; a missing text means null detail (BadRequestPacketExt.java:79-90).
3. Constraint from the class doc: the detail must not contain a credential such as a stream key, because it lands in responses and logs (BadRequestPacketExt.java:26-28, 84-85). This is an authoring rule, not enforced by code.
4. Send rule from the class doc: jibri sends this element only in responses to start requests that set `supports_bad_request` (BadRequestPacketExt.java:30-31). Enforced at the jibri call sites, not here.
5. Parse: registered through `DefaultPacketExtensionProvider`, so attributes and text are set generically (BadRequestPacketExt.java:67-74; [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java]]:91-93). Unknown children of `bad-request` would land in `childExtensions` and not break the parse (R-pr-003).

## Rust design

In `crates/protocol`: `struct BadRequest { detail: Option<String> }`, serialized as the element with optional text. Parse: text present becomes `Some`, absent becomes `None`; unknown children ignored (R-pr-003). Risk: medium because the element is the old-jicofo compatibility gate — the Rust recorder must keep the `supports_bad_request` send rule exactly ([[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIq.java]] fact on the attr; jibri XmppApi facts 8-9), or a stock jicofo retry loop breaks. The gate logic lives in the recorder's API handler, not in the model.

## Performance opportunities

None applies. One optional text element per failed start, a rare event (docs/10-performance-playbook.md#5 items 1-5 trivially bounded).

## Tests and fixtures

`JibriIqProviderTest.java` (worklist item, test_of this family) covers IQ parsing; extend coverage through fixtures. `jibri/start-bad-request-sync.xml`: start IQ with `supports_bad_request='true'` and its synchronous result carrying `failure_reason='error' should_retry='false'` plus `<bad-request>` detail. `jibri/start-bad-request-async.xml`: the async `set` IQ with the element appended only when the sender opted in (jibri XmppApi fact 9). This is the risk gate.

## Open questions

none
