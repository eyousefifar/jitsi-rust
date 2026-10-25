---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/xmpp/config/XmppClientConnectionConfigTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/xmpp/config/XmppClientConnectionConfigTest.kt
lang: kt
loc: 196
kind: test
priority: 2
target: bridge
subsystem: control.xmpp
status: done
decision: port
risk: low
requirements: []
touchpoints: ["xmpp client connection"]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/xmpp/config/XmppClientConnectionConfigTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/config/XmppClientConnectionConfig.kt]]"
---
## Purpose

Parses client XMPP connection configs from the legacy properties namespace, including multi-shard blocks and incomplete-entry rejection.

## In the system

Extends ConfigTest; configs feed XmppConnection construction for the MUC client path.

## Behavior notes

1. A legacy block parses to id "shard", mucNickname "test_nick", disableCertificateVerification true, domain "auth.some.domain.net", hostname "localhost", username "jvb", password "s3cr3t", iqHandlerMode "sync", and null securityMode (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/xmpp/config/XmppClientConnectionConfigTest.kt:30-46).
2. With multiple legacy blocks where one is incomplete, only the complete one is parsed (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/xmpp/config/XmppClientConnectionConfigTest.kt:50-60).
1. Structure (citation-gate pass, grep-verified): the file declares `XmppClientConnectionConfigTest` (XmppClientConnectionConfigTest.kt:26).

## Rust design

Port as `crates/bridge/tests/xmpp_client_connection_config_test.rs`: keep the literal property strings as fixtures; assert parsed struct fields and the skip-incomplete rule.

## Performance opportunities

none applies — config parsing test.

## Tests and fixtures

Port as-is; the connection block above is the primary vector.

## Open questions

none
