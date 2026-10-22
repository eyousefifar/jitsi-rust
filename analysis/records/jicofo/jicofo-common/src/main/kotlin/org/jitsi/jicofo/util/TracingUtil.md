---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/util/TracingUtil.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/util/TracingUtil.kt
lang: kt
loc: 25
kind: source
priority: 2
target: focus
subsystem: focus.runtime
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [tracing, opentelemetry]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
---

## Purpose

Builds OpenTelemetry span attributes for chat-room members and rooms, so every conference lifecycle span carries the same attribute names (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/util/TracingUtil.kt:8-25).

## In the system

Sole user: `JitsiMeetConferenceImpl` decorates its member-joined, member-left, and member-kicked spans with these attributes (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:2964, 2997-2998, 3027-3028).

## Behavior notes

1. `memberAttributes` sets `member.name`, `member.id` (the member JID), `member.role`, and `member.region` (null-safe via `Objects.toString`) (TracingUtil.kt:11-16).
2. `roomAttributes` sets `room.id` (room JID), `room.members`, and `room.visitors` (TracingUtil.kt:19-23).

## Rust design

Two functions returning `tracing` (OTel) field sets, or small structs converted into span attributes at the conference actor's member-event sites. Keep the exact attribute names so traces stay comparable with upstream deployments. The JID renders as its string form; nullable values become the string `"null"` to match `Objects.toString`, or a `tracing` `?Debug` field — decide at port time and keep it uniform.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | Attribute construction happens once per member event, never per message (docs/10-performance-playbook.md#5 item 1). |

## Tests and fixtures

No upstream test exists; the behavior is attribute naming. decision: port with this written reason — the acceptance check is that the ported `JitsiMeetConferenceImpl` member-event spans emit the six attribute names above, verified in the tracing subscriber test added with the conference actor port.

## Open questions

none
