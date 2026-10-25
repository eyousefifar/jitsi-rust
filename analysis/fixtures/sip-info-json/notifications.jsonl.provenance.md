Source: reference/jigasi/src/main/java/org/jitsi/jigasi/sip/SipInfoJsonProtocol.java
Record: analysis/records/jigasi/src/main/java/org/jitsi/jigasi/sip/SipInfoJsonProtocol.md

One JSON object per line, exactly as each create*Notification method builds it
(json-simple insertion order). Message ids 0..3 are the "simple integer counter"
starting at 0; the AV-moderation/heartbeat/visitor/live frames carry no `i` field
(upstream omits it there). `d` values false/true are the notification payloads;
the boolean argument is runtime.
