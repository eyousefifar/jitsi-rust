---
id: jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/util/RedactColibri.kt
repo: jitsi-xmpp-extensions
path: src/main/kotlin/org/jitsi/xmpp/util/RedactColibri.kt
lang: kt
loc: 176
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: low
requirements: [R-pr-001]
touchpoints: ["log redaction"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["jitsi-xmpp-extensions/src/test/kotlin/org/jitsi/xmpp/util/RedactColibriTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java]]"
  - "[[jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/PacketDebugger.java]]"
  - "[[jitsi-xmpp-extensions:src/test/kotlin/org/jitsi/xmpp/util/RedactColibriTest.kt]]"
---
## Purpose

XSLT-based log redaction of sensitive colibri2 values: `http-header/@value` inside `connect`, `conference/@token` (focus namespace), and candidate `ip`/`rel-addr` with a per-address-family masking policy (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/util/RedactColibri.kt:28-153).

## In the system

Used by jvb `Conference` (content logging) and jicofo's `PacketDebugger` before dumping stanzas to logs.

## Behavior notes

1. Header/token redaction replaces the whole value with `[redacted]` (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/util/RedactColibri.kt:42-46, 79-83).
2. IP redaction policy: loopback/unspecified kept verbatim (`0.0.0.0`, `::`, `::1`, `127.*`); global IPv6 (`2*`/`3*` prefixes) becomes `2xxx::xxx`; other IPv6 keeps the first group; any IPv4 becomes `xx.xx.xx.xx`; unrecognized text kept (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/util/RedactColibri.kt:111-133).
3. Candidate `ip` is redacted only for non-relay candidates (`@type != "relay"`); `rel-addr` always (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/util/RedactColibri.kt:142-152).

## Rust design

Port as pure functions in `crates/protocol` (or a util module): walk the parsed element tree and rewrite attributes per facts 1-3 — no XSLT engine. Keep the exact replacement strings (`[redacted]`, `2xxx::xxx`, `xx.xx.xx.xx`) for log-format parity.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: logging-only path, not on any wire or per-packet route. |

## Tests and fixtures

Port `RedactColibriTest.kt` (its XML vectors are the acceptance checks).

## Open questions

none.
