---
id: jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriStatusExts.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriStatusExts.kt
lang: kt
loc: 71
kind: source
priority: 1
target: recorder
subsystem: recorder.api
status: done
decision: port
risk: low
requirements: [R-fc-006]
touchpoints: ["jibri@http://jitsi.org/protocol/jibri"]
rust_crates: []
perf_items: 1
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/api/xmpp/XmppApiTest.kt"]
fixtures_needed: ["jibri/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/JibriStatusManager.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentBusyStatus.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentHealthStatus.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriStatusPacketExt.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriBusyStatusPacketExt.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/health/HealthStatusPacketExt.java]]"
---

## Purpose

Maps jibri's internal status (`JibriStatus`: busy status + health) into the XMPP presence extension `JibriStatusPacketExt` the control MUC consumes, and decides whether a status belongs in the MUC at all (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriStatusExts.kt:44-71).

## In the system

`XmppApi.updatePresence` calls `shouldBeSentToMuc` then `toJibriStatusExt` for every status the `JibriStatusManager` publishes (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:152, 153, 213-220).

## Behavior notes

1. Busy mapping is 1:1 for `BUSY` and `IDLE` (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriStatusExts.kt:30-33).
2. `EXPIRED` busy status throws `RuntimeException` inside the mapping; it must never reach it (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriStatusExts.kt:33).
3. Health maps 1:1 `HEALTHY`/`UNHEALTHY` to `HealthStatusPacketExt.Health` (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriStatusExts.kt:39-42).
4. `toJibriStatusExt` nests a `JibriBusyStatusPacketExt` and a `HealthStatusPacketExt` inside `JibriStatusPacketExt` (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriStatusExts.kt:49-61).
5. `shouldBeSentToMuc` is false exactly when busy status is `EXPIRED`; the extension has no EXPIRED value (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriStatusExts.kt:63-71). So single-use EXPIRED stays internal while IDLE/BUSY publish.

## Rust design

`fn to_presence_extension(status: &JibriStatus) -> Option<JibriStatusExt>` in `recorder::api::xmpp`, returning `None` for EXPIRED (folds facts 2 and 5 into the type system; the throw becomes unrepresentable). The XML assembly uses `crates/protocol` jibri status types serialized with `quick-xml`. Pure functions; direct port.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Build the presence XML lazily, only when a connection task is subscribed | One serialization skipped per filtered status | low | Checklist item 1: status changes are rare but this runs per status per environment; micro |

## Tests and fixtures

`XmppApiTest` covers presence publication through the API. Fixture `jibri/`: one presence stanza with busy+health children, plus an EXPIRED-status case asserting no stanza. These fixtures also serve the `JibriStatusPacketExt` protocol port.

## Open questions

none.
