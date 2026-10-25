Source: reference/jigasi/src/main/java/org/jitsi/jigasi/SipGatewaySession.java
Record: analysis/records/jigasi/src/main/java/org/jitsi/jigasi/SipGatewaySession.md

SIP call heartbeat over SIP INFO JSON (VIA parameter "SIP.INFO" on send). The receive
path (onJSONReceived) matches on the numeric field `t` == SIP_CALL_HEARTBEAT (11), reading
it as a JSON number (Long cast upstream). Sent by createSIPCallHeartBeat with no `i`/`d`.
All SIP INFO JSON sent by SipGatewaySession goes through SipInfoJsonProtocol.sendJson with
{"VIA": "SIP.INFO"}; messages queued while the call is not yet up are flushed in order.
