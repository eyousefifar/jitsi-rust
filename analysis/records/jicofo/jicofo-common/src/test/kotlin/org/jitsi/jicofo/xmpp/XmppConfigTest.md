---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/XmppConfigTest.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/XmppConfigTest.kt
lang: kt
loc: 189
kind: test
priority: 2
target: focus
subsystem: focus.config
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppConfig.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/ConfigHelpers.kt]]"

---
## Purpose

Config spec for the XMPP client, service, and visitor connection configs.

## In the system

Acceptance check for [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppConfig.kt]] and the connection config classes it defines. Pins both legacy property names and new HOCON paths.

## Behavior notes

1. Client defaults: enabled, localhost:5222, username focus, no domain/password (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/XmppConfigTest.kt:32-41).
2. Client legacy keys `org.jitsi.jicofo.HOSTNAME` etc. still load (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/XmppConfigTest.kt:43-60); new keys are `jicofo.xmpp.client.*` (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/XmppConfigTest.kt:62-79).
3. Service connection defaults to disabled with port 6222 (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/XmppConfigTest.kt:85-94); legacy `BRIDGE_MUC_XMPP_*` and new `jicofo.xmpp.service.*` keys both apply (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/XmppConfigTest.kt:96-133).
4. `jicofo.xmpp.visitors` is an empty map by default (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/XmppConfigTest.kt:139-140); each named visitor entry carries its own connection plus a `conference-service` domain (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/XmppConfigTest.kt:142-188).

## Rust design

Port into the `crates/focus` config structs: defaults, legacy-name fallback (or documented drop), and a `visitors` map keyed by name with per-entry conference service. Wire compatibility needs only the HOCON side; the deployed configs use HOCON.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. Vectors are the HOCON blocks at jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/XmppConfigTest.kt:62-79 and 115-133 and 142-188.

## Open questions

none.
