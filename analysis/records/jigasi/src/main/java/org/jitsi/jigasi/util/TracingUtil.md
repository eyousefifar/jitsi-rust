---
id: jigasi:src/main/java/org/jitsi/jigasi/util/TracingUtil.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/util/TracingUtil.java
lang: java
loc: 178
kind: source
priority: 1
target: sip
subsystem: sip.tracing
status: done
decision: port
risk: medium
requirements: [R-fc-001]
touchpoints: ["traceparent XMPP extension (jicofo ↔ jigasi)", "X-Traceparent W3C trace context header (Rayo/SIP)"]
rust_crates: [opentelemetry, tracing]
perf_items: 0
tests_to_port: ["src/test/java/org/jitsi/jigasi/util/TracingUtilTest.java"]
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControl.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipGatewaySession.java]]"
  - "[[jigasi:src/test/java/org/jitsi/jigasi/util/TracingUtilTest.java]]"
---
## Purpose

`TracingUtil` holds jigasi's distributed-tracing helpers. It extracts remote span contexts from the `traceparent` XMPP extension on IQs and from W3C `traceparent` header values on SIP/HTTP, formats the header for outgoing legs, and attaches its own span context to outgoing stanzas (TracingUtil.java:26-33).

## In the system

`CallControl` builds the `dial.out` span from the dial IQ and re-injects the header into the SIP leg (CallControl.java:275-303). `JvbConference` attaches the span to the focus-invite IQ and the BOSH URL header (JvbConference.java:2081-2084). `SipGatewaySession` starts `dial.in` from the INVITE header (SipGatewaySession.java:799-809). The IQ extraction logic is deliberately inlined here, not shared with jicoco-tracing (TracingUtil.java:31-33).

## Behavior notes

1. `TRACEPARENT_HEADER` is `"X-Traceparent"`; it appears both as a Rayo header on dial IQs and as a SIP INVITE header. The `X-` prefix exists so intermediaries such as VoxImplant pass it through (TracingUtil.java:37-43).
2. The tracer is named `"org.jitsi.jigasi"` and is a no-op implementation unless `tracing.enabled` is set (TracingUtil.java:46-50).
3. `remoteContextFromIq` returns `Context.root()` when the IQ carries no `TraceParent` extension (TracingUtil.java:70-82).
4. `remoteContextFromW3CHeader` splits on `-`, requires at least 4 parts (`00-<trace>-<span>-<flags>`), and returns root on null or short input (TracingUtil.java:93-107).
5. `toW3CHeader` formats `"00-" + traceId + "-" + spanId + "-" + flagsHex` (TracingUtil.java:116-121).
6. `attachTraceParent` adds a `TraceParent` extension to a stanza only when the span is non-null and its context is valid (TracingUtil.java:131-148).
7. `remoteContext` rejects invalid trace or span ids (root), falls back to default flags on unparseable flags hex, and wraps the ids as a remote-parent context (TracingUtil.java:154-177).
8. Span linkage is end to end: focus `dial` IQ (extension or header) → jigasi `dial.out` span → `X-Traceparent` extra header on the SIP INVITE → SIP-leg `dial.in` span (CallControl.java:272-303, SipGatewaySession.java:799-809).

The `TraceParent` extension class comes from the jitsi-xmpp-extensions dependency; its element name and namespace are not in the `reference/` clone. `unverified`.

## Rust design

Put the parse/format/attach logic in a small `sip::tracing` module of `crates/sip` on top of the `opentelemetry` crate. The `TraceParent` XMPP extension itself belongs in `crates/protocol` (it is a wire element shared with the focus). Keep the header string `X-Traceparent` and the `00-` version prefix byte-identical; keep the invalid-ids-to-root and bad-flags-to-default fallbacks exactly (facts 4, 7), because the focus side parses with the same rules.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | This code runs once per call setup (facts 3-6), never per packet or per message; allocation count is irrelevant at that rate. |

## Tests and fixtures

Port `TracingUtilTest` (jigasi:src/test/java/org/jitsi/jigasi/util/TracingUtilTest.java:37-135): valid/invalid W3C header parse, all-zero id rejection, round-trip format, malformed flags fallback, IQ extension extraction, and attach no-op cases. No fixtures needed; the tests are self-contained.

## Open questions

1. The `TraceParent` extension element name and namespace are not in `reference/` (dependency newer than the clone). Resolve from a captured dial IQ before writing `crates/protocol` models. blocked: needs live capture or deployment survey — not statically answerable

## 